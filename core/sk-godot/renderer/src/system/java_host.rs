use crate::model::RendererError;
use crate::system::{JavaLibrary, JavaStart, ProcessLocale};
use jni::errors::Error;
use jni::{Env, InitArgsBuilder, JavaVM, JvmError};
use parking_lot::Mutex;
use std::ffi::CString;
use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;

static START: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone)]
pub(crate) struct JavaHost {
    vm: JavaVM,
}

impl JavaHost {
    pub(crate) fn start(
        renderer: &Path,
        library: &JavaLibrary,
        cache: &Path,
    ) -> Result<Self, RendererError> {
        let _start = START.lock();
        if let Some(vm) = JavaLibrary::find_running_vm() {
            return Ok(Self { vm });
        }
        if JavaStart::is_refused() {
            return Err(library.build_rejection(&JavaStart::REFUSAL));
        }
        let options = Self::build_options(renderer, cache)
            .map_err(|error| library.build_rejection(&error))?;
        let options = Self::encode_options(renderer, library, options)?;
        let started = JavaStart::start_vm(library.load()?, options)
            .map_err(|message| library.build_rejection(&message))?;
        let vm = started.map_or_else(|| Self::wait_for_vm(library), Ok)?;
        Ok(Self { vm })
    }

    fn build_class_path(folder: &Path) -> io::Result<String> {
        let mut jars = fs::read_dir(folder)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<io::Result<Vec<_>>>()?;
        jars.retain(|path| path.extension().is_some_and(|extension| extension == "jar"));
        jars.sort();
        let class_path = std::env::join_paths(jars).map_err(io::Error::other)?;
        class_path
            .into_string()
            .map_err(|_| io::Error::other("the path of the addon is not Unicode"))
    }

    fn build_options(renderer: &Path, cache: &Path) -> io::Result<Vec<String>> {
        let class_path = Self::build_class_path(&renderer.join("jars"))?;
        let natives = renderer.join("natives");
        let natives = natives.display();
        let mut options = vec![
            format!("-Djava.class.path={class_path}"),
            format!("-Dscenekit.filament.library.path={natives}"),
            format!("-Dscenekit.filament.data.path={}", cache.display()),
            format!("-Djna.library.path={natives}"),
            format!("-Djna.boot.library.path={natives}"),
        ];
        options.extend(Self::FIXED_OPTIONS.map(str::to_owned));
        Ok(options)
    }

    fn encode_options(
        renderer: &Path,
        library: &JavaLibrary,
        options: Vec<String>,
    ) -> Result<Vec<CString>, RendererError> {
        let build_unreadable = || RendererError::PathUnreadable {
            path: renderer.to_path_buf(),
        };
        if !ProcessLocale::is_path_readable(renderer) {
            return Err(build_unreadable());
        }
        let builder = options
            .into_iter()
            .fold(InitArgsBuilder::new(), InitArgsBuilder::option);
        match builder.options() {
            Ok(options) => Ok(options
                .iter()
                .map(|option| option.clone().into_owned())
                .collect()),
            Err(JvmError::OptStringNotRepresentable { .. }) => Err(build_unreadable()),
            Err(error) => Err(library.build_rejection(error)),
        }
    }

    fn wait_for_vm(library: &JavaLibrary) -> Result<JavaVM, RendererError> {
        for _ in 0..Self::WAIT_ATTEMPTS {
            if let Some(vm) = JavaLibrary::find_running_vm() {
                return Ok(vm);
            }
            thread::sleep(Self::WAIT_PAUSE);
        }
        Err(library.build_rejection(&JavaStart::REFUSAL))
    }

    fn format_failure(error: Error) -> String {
        match error {
            Error::CaughtJavaException { name, msg, .. } if msg == Self::NO_MESSAGE => name,
            Error::CaughtJavaException { msg, .. } => msg,
            other => other.to_string(),
        }
    }

    pub(crate) fn call<T>(
        &self,
        operation: &str,
        run_call: impl FnOnce(&mut Env) -> jni::errors::Result<T>,
    ) -> Result<T, RendererError> {
        self.vm
            .attach_current_thread_for_scope(run_call)
            .map_err(|error| RendererError::CallFailed {
                operation: operation.to_owned(),
                message: Self::format_failure(error),
            })
    }

    const FIXED_OPTIONS: [&str; 13] = [
        "-Djna.nounpack=true",
        "-Djava.awt.headless=true",
        "--enable-native-access=ALL-UNNAMED",
        "-Xrs",
        "-Xmx1g",
        "-XX:-UseG1GC",
        "-XX:-UseParallelGC",
        "-XX:-UseShenandoahGC",
        "-XX:-UseZGC",
        "-XX:+UseSerialGC",
        "-XX:-UsePerfData",
        "-XX:+ErrorFileToStderr",
        "-XX:-CreateCoredumpOnCrash",
    ];
    const NO_MESSAGE: &str = "<NULL>";
    const WAIT_ATTEMPTS: u32 = 1000;
    const WAIT_PAUSE: Duration = Duration::from_millis(10);
}
