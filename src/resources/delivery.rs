//! Keep cancellation visible even if the leader exits before the next waitpid.
use super::Child;

#[derive(Default)]
pub(super) struct Requests {
    pause: bool,
    cancel: i32,
    last_sent: Option<i32>,
}

impl Requests {
    pub(super) fn consume_pause(&mut self) -> bool {
        std::mem::take(&mut self.pause)
    }

    pub(super) fn running(&mut self) {
        // A watcher may handle a signal and run indefinitely. Only a pending
        // stop can still need cancellation when its acknowledgement arrives.
        if !self.pause {
            self.cancel = 0;
        }
    }

    pub(super) fn cancelling(&mut self) -> bool {
        let cancel = std::mem::take(&mut self.cancel);
        cancel != 0 || crate::resources::signals::pending().is_some()
    }

    pub(super) fn reaped(&self, cause: Option<i32>) {
        // waitpid may report "running" before a delivered signal takes effect.
        let matching = self.last_sent.filter(|sent| Some(*sent) == cause);
        crate::resources::signals::retain(matching.unwrap_or(self.cancel), self.pause);
    }
}

impl Child {
    // Stop only the leader until waitpid confirms a stop. A zombie still
    // pins its PID but cannot acknowledge a stop or resume its workers.
    pub(super) fn deliver(&mut self, signal: i32) {
        if signal == 0 {
            return;
        }
        if signal == libc::SIGSTOP {
            self.requests.pause = true;
            self.send(self.pid, signal);
            return;
        }
        self.requests.last_sent = Some(signal);
        self.requests.cancel = signal;
        self.forward(signal);
    }

    pub(super) fn forward(&self, signal: i32) {
        self.send(-self.pid, signal);
    }

    fn send(&self, target: i32, signal: i32) {
        if self.grouped && self.pid > 1 && signal > 0 {
            // SAFETY: the unreaped child pins this PID and its dedicated group.
            unsafe { libc::kill(target, signal) };
        }
    }
}

#[cfg(test)]
#[path = "delivery_test.rs"]
mod tests;
