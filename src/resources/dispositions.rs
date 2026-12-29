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
        super::PAUSE.store(false, Ordering::Relaxed);
        guard.set(libc::SIGCHLD, libc::SIG_DFL)?;
        for signal in FORWARD.into_iter().filter(|s| !super::ignored(*s)) {
            guard.set(signal, record as *const () as libc::sighandler_t)?;
        }
        Some(guard)
    }

    fn set(&mut self, signal: i32, handler: libc::sighandler_t) -> Option<()> {
        let old = replace(signal, handler)?;
        self.0.push((signal, old));
        Some(())
    }
}

#[path = "sigaction.rs"]
mod sigaction;
use sigaction::{replace, restore};

// SIGTSTP with the default disposition lets the kernel discard a stop
// when the process group is orphaned and no job-control shell can resume it.
pub(in crate::resources) fn suspend() {
    if let Some(previous) = replace(libc::SIGTSTP, libc::SIG_DFL) {
        // SAFETY: restore our handler after the kernel resumes or discards the stop.
        unsafe {
            libc::raise(libc::SIGTSTP);
        }
        restore(libc::SIGTSTP, &previous);
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        for (signal, old) in self.0.iter().rev() {
            restore(*signal, old);
        }
        ACTIVE.store(false, Ordering::SeqCst);
    }
}
