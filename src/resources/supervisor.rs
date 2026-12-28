//! A trusted helper leads a new group. It must exit on EOF without starting
//! any work and must not run the payload until it receives the grant byte.

use super::{Queue, Reservation};
use session::Session;
#[cfg(test)]
use std::io::{self, PipeReader, PipeWriter};
#[cfg(test)]
use std::process::Child;
use std::process::ExitStatus;
#[path = "child.rs"]
mod child;
#[path = "program.rs"]
mod program;
#[path = "terminal.rs"]
mod terminal;

#[path = "binding.rs"]
mod binding;
#[path = "cleanup.rs"]
mod cleanup;
#[path = "session.rs"]
mod session;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Failure {
    Spawn,
    Missing,
    Cancelled(i32),
    Terminal,
    Identity,
    Storage,
    Ownership,
    Handshake,
    Reap,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Running,
    Stopping,
    Draining,
    Uncertain,
    NotStarted(Failure),
    Finished(ExitStatus),
}

#[must_use = "poll until cleanup is confirmed, including after a launch failure"]
pub struct Job<'q> {
    cleanup: cleanup::Cleanup<'q>,
    session: Result<Session, Failure>,
    terminal: Option<State>,
}

impl<'q> Job<'q> {
    pub(super) fn command(
        queue: &'q mut Queue,
        slot: Reservation,
        args: Vec<std::ffi::OsString>,
    ) -> Self {
        let session = program::Program::new(args)
            .and_then(|program| child::spawn(&program).ok())
            .map(|(child, writer)| {
                Session::attach(queue, &slot, session::Process::Command(child), writer)
            })
            .ok_or(Failure::Spawn);
        Self {
            cleanup: cleanup::Cleanup::new(queue, slot),
            session,
            terminal: None,
        }
    }

    #[cfg(test)]
    pub fn start(
        queue: &'q mut Queue,
        slot: Reservation,
        spawn: impl FnOnce(PipeReader) -> io::Result<Child>,
    ) -> Self {
        Self::launch(queue, slot, io::pipe(), spawn)
    }

    #[cfg(test)]
    fn launch(
        queue: &'q mut Queue,
        slot: Reservation,
        pipe: io::Result<(PipeReader, PipeWriter)>,
        spawn: impl FnOnce(PipeReader) -> io::Result<Child>,
    ) -> Self {
        let session = pipe.and_then(|(reader, writer)| {
            let child = spawn(reader)?;
            Ok(Session::attach(
                queue,
                &slot,
                session::Process::Fixture(child),
                writer,
            ))
        });
        Self {
            cleanup: cleanup::Cleanup::new(queue, slot),
            session: session.map_err(|_| Failure::Spawn),
            terminal: None,
        }
    }

    /// Retry this operation on storage contention. Never retry the payload.
    pub fn poll(&mut self) -> Result<State, Failure> {
        let state = match self.terminal {
            Some(done) => done,
            None => self.observe()?,
        };
        if matches!(state, State::Finished(_) | State::NotStarted(_)) {
            self.terminal = Some(state);
            let binding = self.session.as_ref().ok().and_then(|s| s.binding.as_ref());
            self.cleanup.complete(binding, state)?;
        }
        Ok(state)
    }

    pub(super) fn completed(&self) -> Option<State> {
        self.terminal
    }

    fn observe(&mut self) -> Result<State, Failure> {
        match &mut self.session {
            Ok(session) => session.poll(),
            Err(reason) => Ok(State::NotStarted(*reason)),
        }
    }
}

#[cfg(test)]
#[path = "supervisor_test.rs"]
mod tests;
