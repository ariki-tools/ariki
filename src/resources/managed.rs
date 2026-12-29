//! Production fork children and the test-only helper share the same grant
//! and cleanup protocol. Only the former may take the controlling terminal.
use super::{Failure, SessionResult, Terminal, child, signals};
use std::io;
use std::process::ExitStatus;

pub(in super::super) enum Process {
    Command(child::Child),
    #[cfg(test)]
    Fixture(std::process::Child),
}

impl Process {
    pub(super) fn prepare(&self, terminal: &mut Terminal, group: i32) -> SessionResult<()> {
        #[cfg(test)]
        if matches!(self, Self::Fixture(_)) {
            return Ok(());
        }
        if !terminal.give(group) {
            return Err(Failure::Terminal);
        }
        match signals::pending() {
            Some(signal) => Err(Failure::Cancelled(signal)),
            None => Ok(()),
        }
    }

    pub(super) fn outcome(&mut self) -> SessionResult<()> {
        match self {
            Self::Command(child) => child.outcome(),
            #[cfg(test)]
            Self::Fixture(_) => Ok(()),
        }
    }

    pub(super) fn id(&self) -> u32 {
        match self {
            Self::Command(child) => child.pid as u32,
            #[cfg(test)]
            Self::Fixture(child) => child.id(),
        }
    }

    #[cfg(test)]
    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        match self {
            Self::Fixture(child) => child.wait(),
            _ => unreachable!(),
        }
    }

    pub(super) fn observe(&mut self, tty: &mut Terminal) -> io::Result<Option<ExitStatus>> {
        match self {
            Self::Command(child) => child.try_wait(tty),
            #[cfg(test)]
            Self::Fixture(child) => child.try_wait(),
        }
    }
}
