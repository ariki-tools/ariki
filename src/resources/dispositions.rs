//! Restore the previous signal dispositions even if installation stops halfway.
use super::{FORWARD, PENDING, record};
use std::sync::atomic::{AtomicBool, Ordering};

static ACTIVE: AtomicBool = AtomicBool::new(false);

pub(in crate::resources) struct Guard(Vec<(i32, libc::sigaction)>);

impl Guard {
    pub fn install() -> Option<Self> {
        if ACTIVE.swap(true, Ordering::SeqCst) {
            return None;
        }
        let mut guard = Guard(Vec::new());
        PENDING.store(0, Ordering::Relaxed);
        guard.set(libc::SIGCHLD, libc::SIG_DFL)?;
        for signal in FORWARD.into_iter().filter(|s| !super::ignored(*s)) {
            guard.set(signal, record as *const () as libc::sighandler_t)?;
        }
        Some(guard)
    }

    fn set(&mut self, signal: i32, handler: libc::sighandler_t) -> Option<()> {
        // SAFETY: initialize mask and handler before installation. Keep the
        // returned previous action until this invocation finishes.
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        let mut old = unsafe { std::mem::zeroed() };
        action.sa_sigaction = handler;
        action.sa_flags = libc::SA_RESTART;
        unsafe { libc::sigemptyset(&mut action.sa_mask) };
        let result = unsafe { libc::sigaction(signal, &action, &mut old) };
        if result != 0 {
            return None;
        }
        self.0.push((signal, old));
        Some(())
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        for (signal, old) in self.0.iter().rev() {
            // SAFETY: restore only dispositions we changed.
            unsafe { libc::sigaction(*signal, old, std::ptr::null_mut()) };
        }
        ACTIVE.store(false, Ordering::SeqCst);
    }
}
