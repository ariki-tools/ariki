//! Forward signals only while the unreaped child pins the process group.
use super::{Child, Terminal};
use std::io;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

impl Child {
    fn forward(&self, signal: i32) {
        if !self.grouped || self.pid <= 1 || signal <= 0 {
            return;
        }
        // SAFETY: the dedicated group ID is pinned by our unreaped child.
        unsafe { libc::kill(-self.pid, signal) };
    }

    pub fn try_wait(&mut self, tty: &mut Terminal) -> io::Result<Option<ExitStatus>> {
        if self.status.is_some() {
            crate::resources::signals::pause_if_requested();
            return Ok(self.status);
        }
        let request = crate::resources::signals::take();
        self.forward(request);
        self.pause_requested |= request == libc::SIGSTOP;
        match self.observe()? {
            Some(raw) if libc::WIFSTOPPED(raw) => self.stopped(tty, libc::WSTOPSIG(raw)),
            Some(raw) => self.status = Some(ExitStatus::from_raw(raw)),
            None => (),
        }
        Ok(self.status)
    }

    fn observe(&self) -> io::Result<Option<i32>> {
        let mut raw = 0;
        let flags = libc::WNOHANG | libc::WUNTRACED;
        // SAFETY: owned child, writable status, no other code reaps it.
        let result = unsafe { libc::waitpid(self.pid, &mut raw, flags) };
        match result {
            -1 => Err(io::Error::last_os_error()),
            0 => Ok(None),
            _ => Ok(Some(raw)),
        }
    }

    fn stopped(&mut self, tty: &mut Terminal, signal: i32) {
        if tty.cannot_resume(signal) {
            // Continuing without the foreground would immediately stop again.
            // Only the dedicated, still-pinned job group may receive this signal.
            self.forward(libc::SIGKILL);
            eprintln!(
                "ariki: job needs a dedicated terminal. Run interactive tests directly without a pipeline."
            );
            return;
        }
        tty.restore();
        self.mirror_stop(signal);
        tty.give(self.pid);
        self.forward(libc::SIGCONT);
    }
    fn mirror_stop(&mut self, signal: i32) {
        if std::mem::take(&mut self.pause_requested) || signal == libc::SIGTSTP {
            crate::resources::signals::suspend();
        } else {
            // SAFETY: mirror an explicit stop of the child in this wrapper only.
            unsafe { libc::raise(libc::SIGSTOP) };
        }
    }
}
