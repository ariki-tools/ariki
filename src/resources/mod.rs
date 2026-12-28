//! Internal test-capacity queue. See README.md for the caller contract.

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod admission;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod clock;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod cpu;
pub mod enqueue;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod feedback;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod native;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod native;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod ticks;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod owner;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod personal;
pub mod policy;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod process;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod recovery;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod runner;
#[cfg(any(target_os = "linux", target_os = "macos"))]
mod signals;
pub mod status;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod storage;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod supervisor;

use rusqlite::{Connection, Result, TransactionBehavior, params};
use std::num::NonZeroU32;
use std::time::Duration;

pub struct Queue(Connection);

#[derive(Clone)]
pub struct Ticket {
    sequence: i64,
    owner: [u8; 16],
}

pub struct Reservation(Ticket);

pub enum Admission {
    Gone,
    /// Reconcile only. Never start a second job.
    AlreadyReserved(Reservation),
    Waiting(status::Wait),
    Reserved(Reservation),
}

/// Trusted local boot identity and sleep-inclusive monotonic milliseconds.
pub struct Instant {
    pub boot: [u8; 16],
    pub millis: i64,
}

impl Queue {
    pub fn open(mut db: Connection, lock_wait: Duration) -> Result<Self> {
        db.busy_timeout(lock_wait.min(Duration::from_millis(i32::MAX as u64)))?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        check_schema(&tx)?;
        tx.execute_batch(SCHEMA)?;
        tx.commit()?;
        Ok(Self(db))
    }

    fn write<T>(&mut self, operation: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = operation(&tx)?;
        tx.commit()?;
        Ok(result)
    }

    /// Exercise the slot invariant independently of sensors in contention tests.
    #[cfg(test)]
    pub fn reserve(
        &mut self,
        ticket: &Ticket,
        snapshot: impl FnOnce() -> Result<(Instant, NonZeroU32)>,
    ) -> Result<Admission> {
        self.write(|tx| {
            let (now, limit) = snapshot()?;
            if ticket.renew(tx, &now)? {
                ticket.claim(tx, limit)
            } else {
                ticket.previous(tx, &now)
            }
        })
    }

    pub fn cancel(&mut self, ticket: &Ticket) -> Result<bool> {
        self.remove(ticket, false)
    }

    /// Only an unbound reservation may be released after failed launch.
    pub fn release(&mut self, reservation: &Reservation) -> Result<bool> {
        self.remove(&reservation.0, true)
    }

    fn remove(&mut self, ticket: &Ticket, reserved: bool) -> Result<bool> {
        self.0
            .execute(REMOVE, params![ticket.sequence, ticket.owner, reserved])
            .map(|count| count == 1)
    }
}

fn check_schema(tx: &Connection) -> Result<()> {
    match tx.query_row("PRAGMA user_version", [], |row| row.get::<_, i64>(0))? {
        0 => tx.execute_batch("PRAGMA user_version = 1")?,
        1 => (),
        _ => return Err(rusqlite::Error::InvalidQuery),
    }
    Ok(())
}

impl Ticket {
    fn from_row(row: &rusqlite::Row<'_>) -> Result<Self> {
        Ok(Self {
            sequence: row.get(0)?,
            owner: row.get(1)?,
        })
    }

    fn renew(&self, tx: &Connection, now: &Instant) -> Result<bool> {
        let live = tx.execute(
            RENEW,
            params![self.sequence, self.owner, now.millis, now.boot],
        )?;
        tx.execute(RETIRE, params![now.boot, now.millis, live as i64])?;
        Ok(live == 1)
    }

    fn previous(&self, tx: &Connection, now: &Instant) -> Result<Admission> {
        let existing: bool = tx.query_row(
            EXISTING,
            params![self.sequence, self.owner, now.boot],
            |row| row.get(0),
        )?;
        Ok(if existing {
            Admission::AlreadyReserved(Reservation(self.clone()))
        } else {
            Admission::Gone
        })
    }

    fn claim(&self, tx: &Connection, limit: NonZeroU32) -> Result<Admission> {
        let changed = tx.execute(CLAIM, params![self.sequence, self.owner, limit.get()])?;
        Ok(if changed == 1 {
            Admission::Reserved(Reservation(self.clone()))
        } else {
            Admission::Waiting(status::snapshot(tx, self.sequence, limit)?)
        })
    }
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS tickets (
    sequence INTEGER PRIMARY KEY AUTOINCREMENT,
    owner BLOB NOT NULL UNIQUE DEFAULT (randomblob(16)),
    boot BLOB NOT NULL,
    heartbeat INTEGER NOT NULL CHECK (heartbeat >= 0),
    lease INTEGER NOT NULL CHECK (lease > 0),
    deadline INTEGER NOT NULL CHECK (deadline > heartbeat),
    reserved INTEGER NOT NULL DEFAULT 0 CHECK (reserved IN (0, 1)),
    supervisor INTEGER NOT NULL CHECK (supervisor > 0),
    birth INTEGER NOT NULL CHECK (birth >= 0),
    scope INTEGER NOT NULL CHECK (scope >= 0),
    leader INTEGER CHECK (leader > 1),
    started INTEGER CHECK (started > 0),
    CHECK ((leader IS NULL AND started IS NULL) OR
           (reserved = 1 AND leader IS NOT NULL AND started IS NOT NULL))
) STRICT;
CREATE INDEX IF NOT EXISTS by_state ON tickets(reserved, sequence);";

const REMOVE: &str = "
DELETE FROM tickets WHERE sequence = ?1 AND owner = ?2 AND reserved = ?3 AND leader IS NULL";

const RENEW: &str = "
UPDATE tickets SET heartbeat = ?3
WHERE sequence = ?1 AND owner = ?2 AND reserved = 0
AND boot = ?4 AND heartbeat <= ?3 AND deadline > ?3 AND ?3 - heartbeat < lease";

const RETIRE: &str = "
DELETE FROM tickets WHERE (boot = ?1 AND reserved = 0 AND (deadline <= ?2 OR ?2 - heartbeat >= lease))
OR (boot <> ?1 AND ?3 = 1)";

const EXISTING: &str = "
SELECT EXISTS(SELECT 1 FROM tickets WHERE sequence = ?1 AND owner = ?2
AND boot = ?3 AND reserved = 1)";

const CLAIM: &str = "
UPDATE tickets SET reserved = 1
WHERE sequence = ?1 AND owner = ?2 AND reserved = 0
AND sequence = (SELECT min(sequence) FROM tickets WHERE reserved = 0)
AND (SELECT count(*) FROM tickets WHERE reserved = 1) < ?3";

#[cfg(test)]
#[path = "queue_test.rs"]
mod tests;
