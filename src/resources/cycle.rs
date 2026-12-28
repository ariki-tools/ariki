//! Keep sample freshness, recovery cadence and feedback per ticket.
use super::Schedule;
use super::{Attempt, Error, Policy, Queue, Reservation, Result, Ticket};
use crate::resources::{
    Admission,
    admission::{Interval, Poll},
    status::Wait,
};
use Admission::{AlreadyReserved, Gone, Reserved, Waiting};
use Poll::{Busy, Degraded, Measure, Queue as State, Refresh};

const FRESH_MS: u32 = 1_000;

pub(super) struct Cycle<'a> {
    queue: &'a mut Queue,
    ticket: &'a Ticket,
    interval: Option<Interval>,
    recovery: Schedule,
}

impl<'a> Cycle<'a> {
    pub(super) fn new(queue: &'a mut Queue, ticket: &'a Ticket) -> Self {
        Self {
            queue,
            ticket,
            interval: None,
            recovery: Schedule::new(),
        }
    }

    pub(super) fn check(&mut self, attempt: &mut Attempt<'_>, policy: Policy) -> Result<Poll> {
        let snapshot = || Ok((attempt.now()?, policy));
        let sample = self.interval.take();
        let age = FRESH_MS.try_into().unwrap();
        let poll = self
            .queue
            .poll(self.ticket, snapshot, sample.as_ref(), age)?;
        attempt.observe(&poll);
        Ok(poll)
    }

    pub(super) fn advance(
        &mut self,
        attempt: &mut Attempt<'_>,
        poll: Poll,
    ) -> Result<Option<Reservation>> {
        match poll {
            Degraded(slot) | State(Reserved(slot)) => return Ok(Some(slot)),
            State(Gone) => return Err(Error::Expired),
            State(AlreadyReserved(_)) => return Err(Error::Queue),
            Measure => self.interval = Some(attempt.sample()?),
            State(Waiting(wait)) => self.wait(attempt, wait)?,
            Busy { .. } | Refresh => attempt.pause(self.ticket, 500)?,
        }
        Ok(None)
    }

    fn wait(&mut self, attempt: &mut Attempt<'_>, wait: Wait) -> Result<()> {
        attempt.timing.depth = wait.depth;
        attempt.timing.active = wait.active;
        if let Some(uncertain) = self.recovery.check(wait.position, self.queue)? {
            (attempt.report)(super::Observation::Uncertain { uncertain });
        }
        attempt.pause(self.ticket, wait.deadline_remaining_ms)
    }
}
