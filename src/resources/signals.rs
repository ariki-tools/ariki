//! Only the single-purpose CLI owns process signal dispositions.
use super::runner::Error;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::time::{Duration, Instant};

const FORWARD: [i32; 5] = [
    libc::SIGTSTP,
    libc::SIGINT,
    libc::SIGTERM,
    libc::SIGHUP,
    libc::SIGQUIT,
];
static PENDING: AtomicI32 = AtomicI32::new(0);

// A stop must never overwrite a pending cancellation. The supervisor waits
// for the child's stopped status before suspending itself.
static PAUSE: AtomicBool = AtomicBool::new(false);

extern "C" fn record(signal: i32) {
    if signal == libc::SIGTSTP {
        PAUSE.store(true, Ordering::Relaxed);
        return;
    }
    PENDING.store(signal, Ordering::Relaxed);
}

#[path = "dispositions.rs"]
mod dispositions;
pub(super) use dispositions::{Guard, suspend};

pub(super) fn pending() -> Option<i32> {
    let signal = PENDING.load(Ordering::Relaxed);
    (signal != 0).then_some(signal)
}

pub(super) fn retain(cancel: i32, pause: bool) {
    if pause {
        PAUSE.store(true, Ordering::Relaxed);
    }
    let _ = PENDING.compare_exchange(0, cancel, Ordering::Relaxed, Ordering::Relaxed);
}

pub(super) fn take() -> i32 {
    let signal = PENDING.swap(0, Ordering::Relaxed);
    if PAUSE.swap(false, Ordering::Relaxed) && signal == 0 {
        return libc::SIGSTOP;
    }
    signal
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

// Once the leader is reaped, pause this wrapper only. Leave the pending
// cancellation for the drain monitor and never signal a reused group ID.
pub(super) fn pause_if_requested() {
    if PAUSE.swap(false, Ordering::Relaxed) && pending().is_none() {
        suspend();
    }
}

pub(super) fn interrupted() -> Result<(), Error> {
    pause_if_requested();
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
