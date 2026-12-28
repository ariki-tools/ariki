//! Validate only the personal resources.tests table supplied by the caller.

use std::num::NonZeroU32;

#[derive(Debug, PartialEq)]
pub struct Policy {
    pub slots: NonZeroU32,
    pub wait_ms: NonZeroU32,
    idle_percent: u8,
}

const SLOTS: &str = "Set resources.tests.max_concurrent to an integer from 1 to 4294967295.";
const IDLE: &str = "Set resources.tests.min_idle_percent to an integer from 0 to 100.";
const WAIT: &str = "Set resources.tests.max_wait_seconds to an integer from 1 to 4294967.";
const UNKNOWN: &str =
    "Use only max_concurrent, min_idle_percent and max_wait_seconds in resources.tests.";

impl Policy {
    pub fn read(mut table: toml::Table) -> Result<Self, &'static str> {
        let slots = positive(&mut table, "max_concurrent");
        let idle = integer(&mut table, "min_idle_percent");
        let seconds = positive(&mut table, "max_wait_seconds");
        if !table.is_empty() {
            return Err(UNKNOWN);
        }
        let slots = slots.ok_or(SLOTS)?;
        let idle_percent = idle.filter(|value| *value <= 100).ok_or(IDLE)?;
        let wait_ms = seconds
            .ok_or(WAIT)?
            .checked_mul(NonZeroU32::new(1000).unwrap())
            .ok_or(WAIT)?;
        Ok(Self {
            slots,
            wait_ms,
            idle_percent: idle_percent as u8,
        })
    }

    pub fn min_idle_percent(&self) -> u8 {
        self.idle_percent
    }
}

fn positive(table: &mut toml::Table, key: &str) -> Option<NonZeroU32> {
    NonZeroU32::new(integer(table, key)?)
}

fn integer(table: &mut toml::Table, key: &str) -> Option<u32> {
    table.remove(key)?.as_integer()?.try_into().ok()
}

#[cfg(test)]
#[path = "policy_test.rs"]
mod tests;
