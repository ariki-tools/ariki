//! A worker waiting for its own reservation can block the entire FIFO.
//! A matching group number is grounds to refuse entry, never to release.

use super::{Instant, Queue, Ticket};
use rusqlite::{TransactionBehavior, params};
use std::num::NonZeroU32;

#[derive(Debug, serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Failure {
    GroupConflict,
    IdentityUnavailable,
    ClockUnavailable,
    Storage {
        #[serde(skip)]
        source: rusqlite::Error,
    },
}

impl From<rusqlite::Error> for Failure {
    fn from(source: rusqlite::Error) -> Self {
        Self::Storage { source }
    }
}

impl Queue {
    pub fn enqueue(
        &mut self,
        clock: impl FnOnce() -> rusqlite::Result<Instant>,
        wait_ms: NonZeroU32,
        lease_ms: NonZeroU32,
    ) -> Result<Ticket, Failure> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let (pid, birth, scope) = super::owner::current().ok_or(Failure::IdentityUnavailable)?;
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        let (pid, birth, scope) = (std::process::id(), 0, 0);
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let now = clock().map_err(|_| Failure::ClockUnavailable)?;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        guard_group(&tx, now.boot, scope, current_group())?;
        let values = params![
            now.boot,
            now.millis,
            wait_ms.get(),
            lease_ms.get(),
            pid,
            birth,
            scope
        ];
        let ticket = tx.query_row(ENQUEUE, values, Ticket::from_row)?;
        tx.commit()?;
        Ok(ticket)
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn current_group() -> i32 {
    // SAFETY: getpgrp reads the calling process's group without sending a signal.
    unsafe { libc::getpgrp() }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn guard_group(
    db: &rusqlite::Connection,
    boot: [u8; 16],
    scope: i64,
    group: i32,
) -> Result<(), Failure> {
    if group <= 0 {
        return Err(Failure::IdentityUnavailable);
    }
    let conflict: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM tickets WHERE reserved = 1
         AND boot = ?1 AND scope = ?2 AND leader = ?3)",
        params![boot, scope, group],
        |row| row.get(0),
    )?;
    if conflict {
        return Err(Failure::GroupConflict);
    }
    Ok(())
}

const ENQUEUE: &str = "
INSERT INTO tickets(boot, heartbeat, deadline, lease, supervisor, birth, scope)
VALUES (?1, ?2, ?2 + ?3, ?4, ?5, ?6, ?7)
RETURNING sequence, owner";

#[cfg(test)]
#[path = "enqueue_test.rs"]
mod tests;
