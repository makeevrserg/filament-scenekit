#[cfg(unix)]
use std::cell::Cell;
use std::ffi::{CStr, CString};
use std::path::Path;
use std::ptr;

#[cfg(unix)]
thread_local! {
    static IS_KEPT: Cell<bool> = const { Cell::new(false) };
}

#[derive(Debug)]
pub struct ProcessLocale {
    name: Option<CString>,
}

impl ProcessLocale {
    #[expect(unsafe_code, reason = "setlocale is a C call")]
    pub(crate) fn read() -> Self {
        // SAFETY: a null locale only reads the current one.
        let name = unsafe { libc::setlocale(libc::LC_ALL, ptr::null()) };
        if name.is_null() {
            return Self { name: None };
        }
        // SAFETY: the pointer is a C string that is copied before the next call of setlocale.
        let name = unsafe { CStr::from_ptr(name) };
        Self {
            name: Some(name.to_owned()),
        }
    }

    #[expect(unsafe_code, reason = "setlocale is a C call")]
    pub(crate) fn restore(&self) {
        let Some(name) = &self.name else {
            return;
        };
        // SAFETY: the name is a C string that setlocale returned.
        unsafe { libc::setlocale(libc::LC_ALL, name.as_ptr()) };
    }

    #[cfg(unix)]
    #[expect(unsafe_code, reason = "uselocale is a C call")]
    pub fn keep_on_thread() {
        if IS_KEPT.replace(true) {
            return;
        }
        // SAFETY: a null locale only reads the current one, and the copy is never freed, so it
        // outlives the thread that uses it.
        unsafe {
            let copy = libc::duplocale(libc::uselocale(ptr::null_mut()));
            if !copy.is_null() {
                libc::uselocale(copy);
            }
        }
    }

    #[cfg(not(unix))]
    pub fn keep_on_thread() {}

    #[cfg(target_os = "linux")]
    #[expect(unsafe_code, reason = "nl_langinfo is a C call")]
    pub(crate) fn is_path_readable(path: &Path) -> bool {
        if path.as_os_str().is_ascii() {
            return true;
        }
        // SAFETY: the item is valid, and the C string is read before the next call.
        let codeset = unsafe { CStr::from_ptr(libc::nl_langinfo(libc::CODESET)) };
        codeset == c"UTF-8"
    }

    #[cfg(not(target_os = "linux"))]
    pub(crate) fn is_path_readable(path: &Path) -> bool {
        path.to_str().is_some()
    }
}
