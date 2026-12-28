//! Only the eligible head asks for CPU readings. A request to measure grants
//! no slot. Return with the interval and re-evaluate under a new writer lock.

use super::cpu::{Decision, Reading};
use super::{Admission, Instant, Queue, Reservation, Ticket, policy::Policy, status};
use rusqlite::{Connection, Result};
use std::num::NonZeroU32;

pub enum Poll {
    Queue(Admission),
    Measure,
    Refresh,
    Busy { idle: u8, minimum: u8 },
    Degraded(Reservation),
}

pub struct Interval {
    pub start: Reading,
    pub end: Reading,
}

impl Queue {
    /// The callback supplies the current validated limits and clock only.
    /// Neither sampling nor waiting belongs in this callback.
    pub fn poll(
        &mut self,
        ticket: &Ticket,
        snapshot: impl FnOnce() -> Result<(Instant, Policy)>,
        interval: Option<&Interval>,
        max_age_ms: NonZeroU32,
    ) -> Result<Poll> {
        self.write(|tx| {
            let (now, policy) = snapshot()?;
            check(tx, ticket, now, policy, interval, max_age_ms)
        })
    }
}

fn check(
    tx: &Connection,
    ticket: &Ticket,
    now: Instant,
    policy: Policy,
    interval: Option<&Interval>,
    max_age_ms: NonZeroU32,
) -> Result<Poll> {
    if !ticket.renew(tx, &now)? {
        return ticket.previous(tx, &now).map(Poll::Queue);
    }
    let wait = status::snapshot(tx, ticket.sequence, policy.slots)?;
    if wait.position != 1 || wait.active >= i64::from(policy.slots.get()) {
        return Ok(Poll::Queue(Admission::Waiting(wait)));
    }
    let decision = evaluate(interval, &now, max_age_ms, policy.min_idle_percent());
    match decision {
        Some(result) => admit(tx, ticket, policy, result),
        None => Ok(Poll::Measure),
    }
}

fn evaluate(
    interval: Option<&Interval>,
    now: &Instant,
    max_age_ms: NonZeroU32,
    minimum: u8,
) -> Option<Decision> {
    if minimum == 0 {
        return Some(Decision::Ready(0));
    }
    let sample = interval?;
    Some(sample.start.assess(&sample.end, now, max_age_ms, minimum))
}

fn admit(tx: &Connection, ticket: &Ticket, policy: Policy, decision: Decision) -> Result<Poll> {
    match decision {
        Decision::Refresh => Ok(Poll::Refresh),
        Decision::Busy(idle) => Ok(Poll::Busy {
            idle,
            minimum: policy.min_idle_percent(),
        }),
        Decision::Ready(_) => ticket.claim(tx, policy.slots).map(Poll::Queue),
        Decision::Unavailable => ticket.claim(tx, policy.slots).map(degraded),
    }
}

fn degraded(admission: Admission) -> Poll {
    match admission {
        Admission::Reserved(slot) => Poll::Degraded(slot),
        other => Poll::Queue(other),
    }
}
