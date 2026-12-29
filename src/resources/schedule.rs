use super::Queue;
use rusqlite::Result;
use std::time::{Duration, Instant};

/// Only the blocked head probes workers. Notify once per waiting request.
pub(in super::super) struct Schedule {
    next: Instant,
    warned: bool,
}

impl Schedule {
    pub(in super::super) fn new() -> Self {
        Self {
            next: Instant::now(),
            warned: false,
        }
    }

    pub(in super::super) fn check(
        &mut self,
        position: i64,
        queue: &mut Queue,
    ) -> Result<Option<usize>> {
        if position != 1 || Instant::now() < self.next {
            return Ok(None);
        }
        self.next = Instant::now() + Duration::from_secs(1);
        let uncertain = queue.recover()?.uncertain;
        if uncertain == 0 || self.warned {
            return Ok(None);
        }
        self.warned = true;
        Ok(Some(uncertain))
    }
}

#[cfg(test)]
#[path = "schedule_test.rs"]
mod tests;
