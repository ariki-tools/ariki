//! Transfer the controlling terminal only if the shell put us in front.
//! Never steal it from an unrelated foreground job.
use std::fs::{File, OpenOptions};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::FileTypeExt;

// A downstream pager shares the wrapper's foreground group. Transferring
// the terminal would suspend that reader and eventually block the writer.
fn piped(output: impl AsFd) -> bool {
    output
        .as_fd()
        .try_clone_to_owned()
        .and_then(|fd| File::from(fd).metadata())
        .is_ok_and(|meta| meta.file_type().is_fifo())
}

// A producer may still be reading the TTY. A parent such as make also
// needs to receive keyboard job control directly, never via a group kill.
fn shared_foreground() -> bool {
    // SAFETY: query only the current parent and process group.
    let parent = unsafe { libc::getppid() };
    // PID zero means the real parent is outside the PID namespace.
    let nested = parent > 0 && unsafe { libc::getpgid(parent) == libc::getpgrp() };
    nested || piped(std::io::stdin()) || piped(std::io::stdout())
}

#[derive(Default)]
pub(super) struct Terminal {
    tty: Option<File>,
    child: i32,
    shared: bool,
}

impl Terminal {
    pub fn give(&mut self, group: i32) -> bool {
        self.shared = shared_foreground();
        if self.shared {
            return true;
        }
        let Ok(tty) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
            return true;
        };
        // SAFETY: query the controlling terminal and this process's group.
        if unsafe { libc::tcgetpgrp(tty.as_raw_fd()) != libc::getpgrp() } {
            return true;
        }
        if !transfer(&tty, group) {
            return false;
        }
        self.tty = Some(tty);
        self.child = group;
        true
    }

    pub fn cannot_resume(&self, signal: i32) -> bool {
        self.shared && matches!(signal, libc::SIGTTIN | libc::SIGTTOU)
    }

    pub fn restore(&mut self) {
        if let Some(tty) = self.tty.take() {
            // SAFETY: the descriptor remains open during the ownership check.
            let foreground = unsafe { libc::tcgetpgrp(tty.as_raw_fd()) };
            if foreground == self.child || foreground == 0 {
                transfer(&tty, unsafe { libc::getpgrp() });
            }
        }
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        self.restore();
    }
}

fn transfer(tty: &File, target: i32) -> bool {
    // SAFETY: block SIGTTOU in this thread while taking the terminal back.
    // Restore the original signal mask on both success and failure.
    unsafe {
        let mut mask = std::mem::zeroed();
        let mut old = std::mem::zeroed();
        libc::sigemptyset(&mut mask);
        libc::sigaddset(&mut mask, libc::SIGTTOU);
        if libc::pthread_sigmask(libc::SIG_BLOCK, &mask, &mut old) != 0 {
            return false;
        }
        let ok = libc::tcsetpgrp(tty.as_raw_fd(), target) == 0;
        libc::pthread_sigmask(libc::SIG_SETMASK, &old, std::ptr::null_mut());
        ok
    }
}

#[cfg(test)]
#[test]
fn distinguish_pipelines_from_file_redirection() {
    let (_reader, writer) = std::io::pipe().unwrap();
    assert!(piped(writer));
    assert!(!piped(tempfile::tempfile().unwrap()));
}
