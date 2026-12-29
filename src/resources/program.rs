//! Prepare all allocations before fork. Use execv directly so a text file
//! without an interpreter line can never trigger an implicit shell.
use std::ffi::{CString, OsString};
#[path = "executable.rs"]
mod executable;
use executable::{c_string, search};

pub(super) struct Program {
    _args: Vec<CString>,
    pointers: Vec<*const libc::c_char>,
    candidates: Vec<CString>,
}

impl Program {
    pub(super) fn new(args: Vec<OsString>) -> Option<Self> {
        let name = args.first().filter(|s| !s.is_empty())?;
        let candidates = search(name)?;
        let args = args
            .iter()
            .map(|arg| c_string(arg))
            .collect::<Option<Vec<_>>>()?;
        let mut pointers: Vec<_> = args.iter().map(|s| s.as_ptr()).collect();
        pointers.push(std::ptr::null());
        Some(Self {
            _args: args,
            pointers,
            candidates,
        })
    }

    pub(super) unsafe fn enter(&self, read: i32, report: i32) -> ! {
        // SAFETY: reset the wrapper's handlers in this child only.
        unsafe { super::super::signals::reset_child() };
        let mut byte = 0u8;
        // SAFETY: stack buffers hold one byte. io::pipe descriptors close on
        // exec. Never return to the Rust runtime in this process.
        let count = unsafe { libc::read(read, (&raw mut byte).cast(), 1) };
        if (count, byte) != (1, 1) {
            unsafe { libc::_exit(125) };
        }
        let code = unsafe { self.execute() }.unwrap_or(126);
        unsafe { libc::write(report, (&raw const code).cast(), 1) };
        unsafe { libc::_exit(code.into()) }
    }

    // Only call in the fork child. The inherited argument buffers stay live
    // until exec replaces the image or the child calls _exit.
    unsafe fn execute(&self) -> Option<u8> {
        let mut failure = 127;
        for path in &self.candidates {
            // SAFETY: both the C strings and pointer list are terminated.
            unsafe { libc::execv(path.as_ptr(), self.pointers.as_ptr()) };
            failure = lookup_failure(failure)?;
        }
        Some(failure)
    }
}

fn lookup_failure(previous: u8) -> Option<u8> {
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::ENOENT | libc::ENOTDIR) => Some(previous),
        Some(libc::EACCES) => Some(126),
        _ => None,
    }
}
