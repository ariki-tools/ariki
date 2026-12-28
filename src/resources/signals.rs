//! Only the single-purpose CLI owns process signal dispositions.
use super::runner::Error;
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::{Duration, Instant};

const FORWARD: [i32; 4] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP, libc::SIGQUIT];
static PENDING: AtomicI32 = AtomicI32::new(0);

extern "C" fn record(signal: i32) {
    PENDING.store(signal, Ordering::Relaxed);
}

#[path = "dispositions.rs"]
mod dispositions;
pub(super) use dispositions::Guard;

pub(super) fn pending() -> Option<i32> {
    let signal = PENDING.load(Ordering::Relaxed);
    (signal != 0).then_some(signal)
}

pub(super) fn take() -> i32 {
    PENDING.swap(0, Ordering::Relaxed)
}

// Preserve inherited ignores such as nohup. sigaction is async-signal-safe.
fn ignored(signal: i32) -> bool {
    // SAFETY: query only, with a valid output buffer.
    unsafe {
        let mut old = std::mem::zeroed();
        libc::sigaction(signal, std::ptr::null(), &mut old) == 0
            && old.sa_sigaction == libc::SIG_IGN
    }
}

/// Called exclusively after fork and before the launch grant.
pub(super) unsafe fn reset_child() {
    for signal in FORWARD.into_iter().filter(|s| !ignored(*s)) {
        // SAFETY: signal changes the child's disposition only.
        unsafe { libc::signal(signal, libc::SIG_DFL) };
    }
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
}

pub(super) fn interrupted() -> Result<(), Error> {
    match pending() {
        Some(signal) => Err(Error::Cancelled { signal }),
        None => Ok(()),
    }
}

pub(super) fn sleep(millis: u32) -> Result<(), Error> {
    let budget = Duration::from_millis(millis.into());
    let start = Instant::now();
    let quantum = Duration::from_millis(25);
    while let Some(left) = budget.checked_sub(start.elapsed()) {
        interrupted()?;
        std::thread::sleep(left.min(quantum));
    }
    interrupted()
}
