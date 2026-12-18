use crate::process::api::ToolRunner;
use crate::process::model::{ToolOutput, ToolRunError};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

static CAPTURE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SystemToolRunner;

impl SystemToolRunner {
    fn build_capture_error(path: &Path, error: std::io::Error) -> ToolRunError {
        ToolRunError::Capture {
            path: path.to_path_buf(),
            source: Box::new(error),
        }
    }

    fn build_wait_error(program: &Path, error: std::io::Error) -> ToolRunError {
        ToolRunError::Wait {
            path: program.to_path_buf(),
            source: Box::new(error),
        }
    }

    fn create_capture_file(path: &Path) -> Result<File, ToolRunError> {
        File::create(path).map_err(|error| Self::build_capture_error(path, error))
    }

    fn load_capture(path: &Path) -> Result<String, ToolRunError> {
        let bytes = std::fs::read(path).map_err(|error| Self::build_capture_error(path, error))?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn kill_child(child: &mut Child, program: &Path) -> Result<(), ToolRunError> {
        child
            .kill()
            .map_err(|error| Self::build_wait_error(program, error))?;
        child
            .wait()
            .map_err(|error| Self::build_wait_error(program, error))?;
        Ok(())
    }

    fn wait_for_exit(
        child: &mut Child,
        program: &Path,
        cancel: &AtomicBool,
    ) -> Result<ExitStatus, ToolRunError> {
        loop {
            if cancel.load(Ordering::Relaxed) {
                Self::kill_child(child, program)?;
                return Err(ToolRunError::Cancelled);
            }
            let polled = child
                .try_wait()
                .map_err(|error| Self::build_wait_error(program, error))?;
            if let Some(status) = polled {
                return Ok(status);
            }
            std::thread::sleep(Self::POLL_INTERVAL);
        }
    }

    fn run_captured(
        command: &mut Command,
        program: &Path,
        stdout_path: &Path,
        stderr_path: &Path,
        cancel: &AtomicBool,
    ) -> Result<ToolOutput, ToolRunError> {
        let stdout = Self::create_capture_file(stdout_path)?;
        let stderr = Self::create_capture_file(stderr_path)?;
        let spawned = command
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::from(stderr))
            .spawn();
        let mut child = spawned.map_err(|error| ToolRunError::Spawn {
            path: program.to_path_buf(),
            source: Box::new(error),
        })?;
        let status = Self::wait_for_exit(&mut child, program, cancel)?;
        Ok(ToolOutput {
            is_success: status.success(),
            stdout: Self::load_capture(stdout_path)?,
            stderr: Self::load_capture(stderr_path)?,
        })
    }

    const POLL_INTERVAL: Duration = Duration::from_millis(10);
}

impl ToolRunner for SystemToolRunner {
    fn run_tool(
        &self,
        command: &mut Command,
        cancel: &AtomicBool,
    ) -> Result<ToolOutput, ToolRunError> {
        if cancel.load(Ordering::Relaxed) {
            return Err(ToolRunError::Cancelled);
        }
        let program = PathBuf::from(command.get_program());
        let sequence = CAPTURE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let capture_name = format!("sk-tool-{}-{sequence}", std::process::id());
        let capture_dir = std::env::temp_dir();
        let stdout_path = capture_dir.join(format!("{capture_name}.stdout"));
        let stderr_path = capture_dir.join(format!("{capture_name}.stderr"));
        let result = Self::run_captured(command, &program, &stdout_path, &stderr_path, cancel);
        let stdout_removal = std::fs::remove_file(&stdout_path);
        let stderr_removal = std::fs::remove_file(&stderr_path);
        let output = result?;
        stdout_removal.map_err(|error| Self::build_capture_error(&stdout_path, error))?;
        stderr_removal.map_err(|error| Self::build_capture_error(&stderr_path, error))?;
        Ok(output)
    }
}
