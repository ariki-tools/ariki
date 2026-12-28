//! Poll locally. CPU reads and backoff never hold the transaction.
use super::super::recovery::Schedule;
use super::super::{Ticket, admission::Interval, cpu::Reading, enqueue};
use super::{Attempt, Error, Observation, Policy, Queue, Reservation, Result, signals};
use signals::{interrupted, sleep};
use std::time::Instant;

const LEASE_MS: u32 = 15_000;
#[path = "cycle.rs"]
mod cycle;
use cycle::Cycle;

impl Attempt<'_> {
    pub(super) fn wait(
        &mut self,
        queue: &mut Queue,
        mut policy: impl FnMut() -> std::result::Result<Policy, &'static str>,
    ) -> Result<Reservation> {
        let initial = policy().map_err(|_| Error::Policy)?;
        let ticket = queue
            .enqueue(|| self.now(), initial.wait_ms, LEASE_MS.try_into().unwrap())
            .map_err(entry_error)?;
        let result = self.poll(queue, &ticket, initial.wait_ms.get(), &mut policy);
        if result.is_err() {
            // Preserve the original signal or failure. A missed cancellation
            // expires with the waiting lease and can never grant a launch.
            let _ = queue.cancel(&ticket);
        }
        result
    }

    fn now(&self) -> rusqlite::Result<super::super::Instant> {
        self.clock.now().ok_or(rusqlite::Error::InvalidQuery)
    }

    fn poll(
        &mut self,
        queue: &mut Queue,
        ticket: &Ticket,
        wait_ms: u32,
        policy: &mut impl FnMut() -> std::result::Result<Policy, &'static str>,
    ) -> Result<Reservation> {
        let mut cycle = Cycle::new(queue, ticket, wait_ms);
        loop {
            interrupted()?;
            let current = policy().map_err(|_| Error::Policy)?;
            let poll = cycle.check(self, current)?;
            if let Some(slot) = cycle.advance(self, poll)? {
                return Ok(slot);
            }
        }
    }

    fn waiting(
        &mut self,
        ticket: &Ticket,
        wait: crate::resources::status::Wait,
        uncertain: Option<usize>,
    ) -> Result<()> {
        self.timing.depth = wait.depth;
        self.timing.active = wait.active;
        if let Some(uncertain) = uncertain {
            (self.report)(Observation::Uncertain { uncertain });
        }
        self.pause(ticket, wait.deadline_remaining_ms)
    }

    fn observe(&mut self, poll: &super::super::admission::Poll) {
        if let Some(event) = self.feedback.update(poll) {
            (self.report)(Observation::Admission(event));
        }
    }

    fn sample(&mut self) -> Result<Interval> {
        let begin = Instant::now();
        let read = || Reading::collect(&self.clock).ok_or(Error::Unavailable);
        let start = read()?;
        let result = sleep(100).and_then(|_| read());
        self.timing.sample_ms += begin.elapsed().as_millis();
        Ok(Interval {
            start,
            end: result?,
        })
    }

    fn pause(&mut self, ticket: &Ticket, remaining: u32) -> Result<()> {
        let begin = Instant::now();
        let jitter = u32::from(ticket.owner[0]) % 75;
        let result = sleep(remaining.min(500 + jitter));
        self.timing.wait_ms += begin.elapsed().as_millis();
        result
    }
}

fn entry_error(error: enqueue::Failure) -> Error {
    match error {
        enqueue::Failure::GroupConflict => Error::GroupConflict,
        enqueue::Failure::Storage { .. } => Error::Queue,
        _ => Error::Unavailable,
    }
}
