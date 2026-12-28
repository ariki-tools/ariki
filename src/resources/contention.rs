//! Keep the original wait budget during contention. After acquiring the
//! lock the database also checks boot, heartbeat and deadline atomically.
use super::{Error, Result};
use std::time::{Duration, Instant};

pub(super) struct Budget(Instant);

impl Budget {
    pub(super) fn new(wait_ms: u32) -> Self {
        Self(Instant::now() + Duration::from_millis(wait_ms.into()))
    }

    pub(super) fn resolve<T>(&self, result: rusqlite::Result<T>, retry: T) -> Result<T> {
        let error = match result {
            Ok(value) => return Ok(value),
            Err(error) => error,
        };
        if error.sqlite_error_code() != Some(rusqlite::ErrorCode::DatabaseBusy) {
            return Err(Error::Queue);
        }
        (Instant::now() < self.0)
            .then_some(retry)
            .ok_or(Error::Expired)
    }
}
