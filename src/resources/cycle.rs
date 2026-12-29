use super::Schedule;
use super::{Attempt, Error, Policy, Queue, Reservation, Result, Ticket};
use crate::resources::Admission::{AlreadyReserved, Gone, Reserved, Waiting};
use crate::resources::admission::{Interval, Poll};
use Poll::{Busy, Degraded, Measure, Queue as State, Refresh};

#[path = "contention.rs"]
mod contention;

const FRESH_MS: u32 = 1_000;

pub(super) struct Cycle<'a> {
    queue: &'a mut Queue,
    ticket: &'a Ticket,
    interval: Option<Interval>,
    recovery: Schedule,
    contention: contention::Budget,
}

impl<'a> Cycle<'a> {
    pub(super) fn new(queue: &'a mut Queue, ticket: &'a Ticket, wait_ms: u32) -> Self {
        Self {
            queue,
            ticket,
            interval: None,
            recovery: Schedule::new(),
            contention: contention::Budget::new(wait_ms),
        }
    }

    pub(super) fn check(&mut self, attempt: &mut Attempt<'_>, policy: Policy) -> Result<Poll> {
        let snapshot = || Ok((attempt.now()?, policy));
        let sample = self.interval.take();
        let age = FRESH_MS.try_into().unwrap();
        let reading = self.queue.poll(self.ticket, snapshot, sample.as_ref(), age);
        let poll = self.contention.resolve(reading, Poll::Refresh)?;
        attempt.observe(&poll);
        Ok(poll)
    }
}
impl Cycle<'_> {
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

    fn wait(
        &mut self,
        attempt: &mut Attempt<'_>,
        wait: crate::resources::status::Wait,
    ) -> Result<()> {
        let result = self.recovery.check(wait.position, self.queue);
        let uncertain = self.contention.resolve(result, None)?;
        attempt.waiting(self.ticket, wait, uncertain)
    }
}
