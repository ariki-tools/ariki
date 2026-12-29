use super::super::{process::Group, signals};
use super::{Failure, Queue, Reservation, State, binding::Binding};
use super::{child, terminal::Terminal};
use std::io::{PipeWriter, Write};
use std::process::ExitStatus;

type SessionResult<T> = Result<T, Failure>;

#[path = "managed.rs"]
mod managed;
pub(super) use managed::Process;

pub(super) struct Session {
    pub(super) child: Process,
    pub(super) binding: Option<Binding>,
    terminal: Terminal,
    grant: SessionResult<()>,
}

impl Session {
    pub(super) fn attach(
        queue: &mut Queue,
        slot: &Reservation,
        child: Process,
        mut writer: PipeWriter,
    ) -> Self {
        let mut terminal = Terminal::default();
        let binding = Binding::inspect(child.id());
        let grant = binding.as_ref().ok_or(Failure::Identity).and_then(|id| {
            id.bind(queue, slot)?;
            child.prepare(&mut terminal, id.leader.pid)?;
            writer.write_all(&[1]).map_err(|_| Failure::Handshake)
        });
        Self {
            child,
            binding,
            terminal,
            grant,
        }
    }

    pub(super) fn poll(&mut self) -> SessionResult<State> {
        let observed = self.child.observe(&mut self.terminal);
        let Some(status) = observed.map_err(|_| Failure::Reap)? else {
            return Ok(self.pending());
        };
        self.drain(status)
    }

    fn drain(&mut self, status: ExitStatus) -> SessionResult<State> {
        self.terminal.restore();
        let Some(id) = &self.binding else {
            return Ok(State::NotStarted(Failure::Identity));
        };
        match id.leader.group() {
            Group::Present => return Ok(self.draining()),
            Group::Unknown => return Ok(State::Uncertain),
            Group::Empty => (),
        }
        let launch = self.grant.and_then(|_| self.child.outcome());
        Self::outcome(launch, status)
    }

    fn draining(&self) -> State {
        // Once reaped, the numeric group alone cannot authorize delivery.
        if signals::pending().is_some() {
            return State::Uncertain;
        }
        State::Draining
    }

    fn pending(&self) -> State {
        match self.grant {
            Ok(()) => State::Running,
            Err(_) => State::Stopping,
        }
    }

    fn outcome(launch: SessionResult<()>, status: ExitStatus) -> SessionResult<State> {
        match launch {
            Ok(()) => Ok(State::Finished(status)),
            Err(Failure::Ownership) => Err(Failure::Ownership),
            Err(reason) => Ok(State::NotStarted(reason)),
        }
    }
}
