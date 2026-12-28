//! Sample twice outside the writer lock. Recheck the whole interval under
//! the lock so a pause during measurement cannot produce a fresh result.

use super::{Instant, clock::Clock, native, ticks::Ticks};
use std::num::NonZeroU32;

#[derive(Debug, PartialEq)]
pub enum Decision {
    Refresh,
    Busy(u8),
    Ready(u8),
    Unavailable,
}

pub struct Reading {
    at: Instant,
    ticks: Option<Ticks>,
}

impl Reading {
    pub fn collect(clock: &Clock) -> Option<Self> {
        Some(Self {
            at: clock.now()?,
            ticks: native::ticks(),
        })
    }

    pub fn assess(
        &self,
        end: &Self,
        now: &Instant,
        max_age_ms: NonZeroU32,
        minimum: u8,
    ) -> Decision {
        if !self.at.fresh_until(&end.at, now, max_age_ms) {
            return Decision::Refresh;
        }
        self.compare(end, minimum)
    }

    fn compare(&self, end: &Self, minimum: u8) -> Decision {
        let (Some(start), Some(finish)) = (&self.ticks, &end.ticks) else {
            return Decision::Unavailable;
        };
        match start.idle_until(finish) {
            None => Decision::Refresh,
            Some(idle) if idle < minimum => Decision::Busy(idle),
            Some(idle) => Decision::Ready(idle),
        }
    }
}

impl Ticks {
    pub(super) fn idle_until(&self, end: &Self) -> Option<u8> {
        let mut total = 0_u128;
        for (before, after) in self.0.iter().zip(end.0) {
            total += u128::from(after.checked_sub(*before)?);
        }
        let idle = u128::from(end.0[0] - self.0[0]);
        u8::try_from((idle * 100).checked_div(total)?).ok()
    }
}

#[cfg(test)]
#[path = "cpu_test.rs"]
mod tests;
