use crate::cli::model::{CliArgs, CliError, CliReport, CompilePreset};
use crate::cli::util::parse_cli_args;
use crate::material::model::{Material, Options, Shader};
use crate::material::util::generate_full;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, ExitCode};

fn is_generated_artifact(path: &Path) -> bool {
    let name = path.file_name().and_then(OsStr::to_str).unwrap_or_default();
    let is_shader = matches!(
        path.extension().and_then(OsStr::to_str),
        Some("mat" | "filamat")
    );
    name.ends_with(".params.json") || is_shader
}

fn remove_stale_outputs(dir: &Path) -> Result<(), CliError> {
    let entries = fs::read_dir(dir).map_err(|error| CliError::CleanDir {
        path: dir.to_path_buf(),
        source: Box::new(error),
    })?;
    for entry in entries {
        let path = entry
            .map_err(|error| CliError::CleanDir {
                path: dir.to_path_buf(),
                source: Box::new(error),
            })?
            .path();
        if is_generated_artifact(&path) {
            fs::remove_file(&path).map_err(|error| CliError::CleanDir {
                path: dir.to_path_buf(),
                source: Box::new(error),
            })?;
        }
    }
    Ok(())
}

fn write_material_params(out_dir: &Path, materials: &[Material]) -> Result<(), CliError> {
    for material in materials {
        let params = serde_json::to_string_pretty(&material.params).unwrap_or_default();
        let target = out_dir.join(format!("{}.params.json", material.id));
        fs::write(target, params).map_err(|error| CliError::WriteOutput {
            source: Box::new(error),
        })?;
    }
    Ok(())
}

fn find_compile_failure(matc: &Path, flags: &[String], mat: &Path) -> Option<String> {
    let out = mat.with_extension("filamat");
    let result = match Command::new(matc)
        .args(flags)
        .arg("-o")
        .arg(&out)
        .arg(mat)
        .output()
    {
        Ok(output) => output,
        Err(error) => return Some(format!("cannot run {}: {error}", matc.display())),
    };
    if result.status.success() {
        return None;
    }
    Some(format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    ))
}

fn build_matc_flags(args: &CliArgs) -> Vec<String> {
    args.preset
        .map(CompilePreset::as_flags)
        .unwrap_or_default()
        .iter()
        .copied()
        .map(String::from)
        .chain(args.extra.iter().cloned())
        .collect()
}

fn write_shaders(
    args: &CliArgs,
    shaders: &[Shader],
    flags: &[String],
    warnings: Vec<String>,
) -> Result<CliReport, CliError> {
    let mut lines = Vec::new();
    let mut failed = 0;
    for shader in shaders {
        let path = args.out_dir.join(format!("{}.mat", shader.file));
        fs::write(&path, &shader.source).map_err(|error| CliError::WriteOutput {
            source: Box::new(error),
        })?;
        if args.preset.is_none() {
            lines.push(format!("wrote {}", shader.file));
            continue;
        }
        match find_compile_failure(&args.matc, flags, &path) {
            None => lines.push(format!("ok   {}", shader.file)),
            Some(message) => {
                failed += 1;
                lines.push(format!("FAIL {}\n{message}", shader.file));
            }
        }
    }
    Ok(CliReport {
        lines,
        warnings,
        failed,
    })
}

fn execute_cli(args: &CliArgs) -> Result<CliReport, CliError> {
    let text = fs::read_to_string(&args.manifest).map_err(|error| CliError::ReadManifest {
        path: args.manifest.clone(),
        source: Box::new(error),
    })?;
    let options = Options {
        asset_root: args.manifest.parent().map(Path::to_path_buf),
    };
    let output = generate_full(&text, &options)?;
    fs::create_dir_all(&args.out_dir).map_err(|error| CliError::CreateDir {
        path: args.out_dir.clone(),
        source: Box::new(error),
    })?;
    remove_stale_outputs(&args.out_dir)?;
    write_material_params(&args.out_dir, &output.materials)?;
    let flags = build_matc_flags(args);
    write_shaders(args, &output.shaders, &flags, output.warnings)
}

#[expect(clippy::print_stdout, reason = "CLI console output")]
fn write_output_line(line: &str) {
    println!("{line}");
}

pub fn run_cli() -> ExitCode {
    let args = match parse_cli_args(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(error) => {
            write_output_line(&error.to_string());
            return ExitCode::from(2);
        }
    };
    let report = match execute_cli(&args) {
        Ok(report) => report,
        Err(error) => {
            write_output_line(&error.to_string());
            return ExitCode::FAILURE;
        }
    };
    for line in &report.lines {
        write_output_line(line);
    }
    for warning in &report.warnings {
        write_output_line(&format!("warning: {warning}"));
    }
    if report.failed > 0 {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
