//! A boot identity is stable for the lifetime of a process. Read it before
//! entering the queue and read the continuous clock inside each transaction.

use super::{Instant, native};
use std::num::NonZeroU32;

pub struct Clock {
    boot: [u8; 16],
}

impl Clock {
    pub fn open() -> Option<Self> {
        let id = native::boot_id()?;
        Some(Self { boot: decode(&id)? })
    }

    pub fn now(&self) -> Option<Instant> {
        Some(Instant {
            boot: self.boot,
            millis: native::millis()?,
        })
    }
}

fn decode(id: &str) -> Option<[u8; 16]> {
    let pieces: Vec<_> = id.split('-').collect();
    if !pieces.iter().map(|s| s.len()).eq([8, 4, 4, 4, 12]) {
        return None;
    }
    let digits = pieces.concat();
    if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u128::from_str_radix(&digits, 16).ok()?;
    (value != 0).then_some(value.to_be_bytes())
}

impl Instant {
    pub(super) fn fresh_until(&self, end: &Self, now: &Instant, max_age_ms: NonZeroU32) -> bool {
        self.boot == now.boot
            && end.boot == now.boot
            && in_window(self.millis, end.millis, now.millis, max_age_ms)
    }
}

fn in_window(start: i64, end: i64, now: i64, max_age_ms: NonZeroU32) -> bool {
    start >= 0 && start < end && end <= now && now - start <= i64::from(max_age_ms.get())
}

#[cfg(test)]
#[path = "clock_test.rs"]
mod tests;
