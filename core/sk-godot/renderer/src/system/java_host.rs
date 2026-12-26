use crate::model::RendererError;
use crate::system::JavaLibrary;
use jni::errors::{Error, JniError, StartJvmError};
use jni::{Env, InitArgsBuilder, JNIVersion, JavaVM};
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::Path;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub(crate) struct JavaHost {
    vm: JavaVM,
}

impl JavaHost {
    pub(crate) fn start(renderer: &Path, library: &JavaLibrary) -> Result<Self, RendererError> {
        if let Some(vm) = JavaLibrary::find_running_vm() {
            return Ok(Self { vm });
        }
        library.load()?;
        let options = Self::build_options(renderer)
            .map_err(|error| Self::build_rejection(library, &error))?;
        let vm = Self::create_vm(library, options)?;
        Ok(Self { vm })
    }

    fn build_rejection(library: &JavaLibrary, error: &dyn Display) -> RendererError {
        RendererError::LibraryRejected {
            path: library.path.clone(),
            message: error.to_string(),
        }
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

    fn build_options(renderer: &Path) -> io::Result<Vec<String>> {
        let class_path = Self::build_class_path(&renderer.join("jars"))?;
        let natives = renderer.join("natives");
        let natives = natives.display();
        let mut options = vec![
            format!("-Djava.class.path={class_path}"),
            format!("-Dscenekit.filament.library.path={natives}"),
            format!("-Djna.library.path={natives}"),
            format!("-Djna.boot.library.path={natives}"),
        ];
        options.extend(Self::FIXED_OPTIONS.map(str::to_owned));
        Ok(options)
    }

    fn wait_for_vm(library: &JavaLibrary) -> Result<JavaVM, RendererError> {
        for _ in 0..Self::WAIT_ATTEMPTS {
            if let Some(vm) = JavaLibrary::find_running_vm() {
                return Ok(vm);
            }
            thread::sleep(Self::WAIT_PAUSE);
        }
        Err(Self::build_rejection(
            library,
            &"the Java runtime does not start",
        ))
    }

    fn create_vm(library: &JavaLibrary, options: Vec<String>) -> Result<JavaVM, RendererError> {
        let start_vm = || {
            let args = options
                .into_iter()
                .fold(InitArgsBuilder::new(), InitArgsBuilder::option)
                .version(JNIVersion::V10)
                .build()
                .map_err(|error| error.to_string())?;
            match JavaVM::with_libjvm(args, || Ok(&library.path)) {
                Ok(vm) => Ok(Some(vm)),
                Err(StartJvmError::Create(Error::JniCall(JniError::AlreadyCreated))) => Ok(None),
                Err(error) => Err(error.to_string()),
            }
        };
        let builder = thread::Builder::new()
            .name("scenekit-java".to_owned())
            .stack_size(Self::STACK_SIZE);
        let started = thread::scope(|scope| {
            builder
                .spawn_scoped(scope, start_vm)
                .map_err(|error| error.to_string())?
                .join()
                .unwrap_or_else(|_| Err("the start of the Java runtime panicked".to_owned()))
        });
        match started.map_err(|message| Self::build_rejection(library, &message))? {
            Some(vm) => Ok(vm),
            None => Self::wait_for_vm(library),
        }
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

    const FIXED_OPTIONS: [&str; 9] = [
        "-Djna.nounpack=true",
        "-Djava.awt.headless=true",
        "--enable-native-access=ALL-UNNAMED",
        "-Xrs",
        "-Xmx1g",
        "-XX:+UseSerialGC",
        "-XX:-UsePerfData",
        "-XX:+ErrorFileToStderr",
        "-XX:-CreateCoredumpOnCrash",
    ];
    const NO_MESSAGE: &str = "<NULL>";
    const STACK_SIZE: usize = 8 * 1024 * 1024;
    const WAIT_ATTEMPTS: u32 = 1000;
    const WAIT_PAUSE: Duration = Duration::from_millis(10);
}
