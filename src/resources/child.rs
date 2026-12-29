//! A gated fork keeps all three standard descriptors untouched. The parent
//! sets the group and commits its identity before granting execution.
use super::{Failure, program::Program, terminal::Terminal};
use std::io::{self, PipeReader, PipeWriter, Read};
use std::os::fd::AsRawFd;
#[path = "delivery.rs"]
mod delivery;
#[path = "job_control.rs"]
mod job_control;
use std::process::ExitStatus;

pub(super) struct Child {
    pub pid: i32,
    grouped: bool,
    requests: delivery::Requests,
    status: Option<ExitStatus>,
    error: PipeReader,
}

pub(super) fn spawn(program: &Program) -> io::Result<(Child, PipeWriter)> {
    let (read, grant) = io::pipe()?;
    let (error, report) = io::pipe()?;
    // SAFETY: the child takes only the async-signal-safe path below. No
    // allocator, unwinding, SQLite or application callbacks run before exec.
    let pid = unsafe { libc::fork() };
    if pid < 0 {
        return Err(io::Error::last_os_error());
    }
    if pid == 0 {
        // SAFETY: all descriptors belong to this fork. Closing our copy of
        // the writer ensures EOF denies the grant if the supervisor dies.
        unsafe {
            libc::close(grant.as_raw_fd());
            libc::close(error.as_raw_fd());
            program.enter(read.as_raw_fd(), report.as_raw_fd());
        }
    }
    // SAFETY: this is our unreaped child, blocked before exec.
    let grouped = unsafe { libc::setpgid(pid, pid) } == 0;
    let child = Child {
        pid,
        grouped,
        requests: delivery::Requests::default(),
        status: None,
        error,
    };
    Ok((child, grant))
}

impl Child {
    pub fn outcome(&mut self) -> Result<(), Failure> {
        let mut byte = [0u8];
        match self.error.read(&mut byte) {
            Ok(0) => Ok(()),
            Ok(_) if byte[0] == 127 => Err(Failure::Missing),
            Ok(_) => Err(Failure::Spawn),
            Err(_) => Err(Failure::Handshake),
        }
    }
}
