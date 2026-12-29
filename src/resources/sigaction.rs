//! Install and restore POSIX signal handlers with initialized masks.
pub(super) fn replace(signal: i32, handler: libc::sighandler_t) -> Option<libc::sigaction> {
    // SAFETY: initialize mask and handler before installation. Keep the
    // returned previous action until this invocation finishes.
    let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
    let mut old = unsafe { std::mem::zeroed() };
    action.sa_sigaction = handler;
    action.sa_flags = libc::SA_RESTART;
    unsafe { libc::sigemptyset(&mut action.sa_mask) };
    let result = unsafe { libc::sigaction(signal, &action, &mut old) };
    (result == 0).then_some(old)
}

pub(super) fn restore(signal: i32, previous: &libc::sigaction) {
    // SAFETY: restore only dispositions returned by a successful replacement.
    unsafe { libc::sigaction(signal, previous, std::ptr::null_mut()) };
}
