use crate::system::ProcessLocale;
use jni::{JavaVM, sys};
use std::cell::Cell;
use std::ffi::{CString, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::thread;

pub(crate) type CreateJavaVm =
    unsafe extern "system" fn(*mut *mut sys::JavaVM, *mut *mut c_void, *mut c_void) -> i32;

type StartResult = Result<Option<JavaVM>, String>;

static IS_REFUSED: AtomicBool = AtomicBool::new(false);

thread_local! {
    static CURRENT: Cell<Option<JavaStart>> = const { Cell::new(None) };
}

#[derive(Debug)]
pub(crate) struct JavaStart {
    locale: ProcessLocale,
    result: SyncSender<StartResult>,
}

impl JavaStart {
    fn finish(self, result: StartResult) {
        self.locale.restore();
        drop(self.result.send(result));
    }

    extern "system" fn on_abort() {
        let Ok(Some(start)) = CURRENT.try_with(Cell::take) else {
            return;
        };
        IS_REFUSED.store(true, Ordering::Release);
        start.finish(Err(Self::REFUSAL.to_owned()));
        loop {
            thread::park();
        }
    }

    #[expect(unsafe_code, reason = "JNI_CreateJavaVM is a C call")]
    fn create_vm(create_vm: CreateJavaVm, options: &[CString]) -> StartResult {
        let on_abort = Self::on_abort as extern "system" fn();
        let mut options: Vec<sys::JavaVMOption> = options
            .iter()
            .map(|option| sys::JavaVMOption {
                optionString: option.as_ptr().cast_mut(),
                extraInfo: ptr::null_mut(),
            })
            .collect();
        options.push(sys::JavaVMOption {
            optionString: c"abort".as_ptr().cast_mut(),
            extraInfo: on_abort as *mut c_void,
        });
        let count = i32::try_from(options.len()).map_err(|error| error.to_string())?;
        let mut arguments = sys::JavaVMInitArgs {
            version: sys::JNI_VERSION_10,
            nOptions: count,
            options: options.as_mut_ptr(),
            ignoreUnrecognized: sys::JNI_FALSE,
        };
        let arguments = (&raw mut arguments).cast();
        let mut vm = ptr::null_mut();
        let mut env = ptr::null_mut();
        // SAFETY: the arguments and the strings they point to live until the call returns, and the
        // abort hook has the signature that the invocation API defines.
        let status = unsafe { create_vm(&raw mut vm, &raw mut env, arguments) };
        if status == sys::JNI_EEXIST {
            return Ok(None);
        }
        if status != sys::JNI_OK {
            return Err(Self::REFUSAL.to_owned());
        }
        // SAFETY: the call succeeded, so the machine is valid, and this thread, which the call
        // attached, uses no Java reference.
        unsafe { ((**vm).v1_1.DetachCurrentThread)(vm) };
        // SAFETY: the pointer is the running machine, which is never destroyed.
        Ok(Some(unsafe { JavaVM::from_raw(vm) }))
    }

    pub(crate) fn start_vm(create_vm: CreateJavaVm, options: Vec<CString>) -> StartResult {
        let (sender, receiver) = mpsc::sync_channel(1);
        let start_vm = move || {
            CURRENT.set(Some(Self {
                locale: ProcessLocale::read(),
                result: sender,
            }));
            let result = Self::create_vm(create_vm, &options);
            if let Some(start) = CURRENT.take() {
                start.finish(result);
            }
        };
        let builder = thread::Builder::new()
            .name("scenekit-java".to_owned())
            .stack_size(Self::STACK_SIZE);
        #[expect(
            clippy::disallowed_methods,
            reason = "a Java runtime that refuses to start keeps its thread, so nothing can join it"
        )]
        let thread = builder.spawn(start_vm).map_err(|error| error.to_string())?;
        drop(thread);
        receiver.recv().map_err(|error| error.to_string())?
    }

    pub(crate) fn is_refused() -> bool {
        IS_REFUSED.load(Ordering::Acquire)
    }

    pub(crate) const REFUSAL: &str = "the Java runtime refused to start or crashed while starting, \
         and its message is in the output of Godot. When JAVA_TOOL_OPTIONS or _JAVA_OPTIONS is set, \
         start Godot without it";
    const STACK_SIZE: usize = 8 * 1024 * 1024;
}
