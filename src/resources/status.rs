//! Counts are captured in the admission transaction so a later poll cannot
//! change the explanation of an earlier decision.

use rusqlite::{Connection, Result};
use std::num::NonZeroU32;

#[derive(Debug, PartialEq)]
pub enum Reason {
    EarlierTickets,
    Capacity,
}

#[derive(Debug, PartialEq)]
pub struct Wait {
    pub position: i64,
    pub depth: i64,
    pub active: i64,
    pub limit: NonZeroU32,
    /// Renew before the heartbeat lease expires, even if this budget is larger.
    pub deadline_remaining_ms: u32,
}

impl Wait {
    pub fn reason(&self) -> Reason {
        if self.position > 1 {
            Reason::EarlierTickets
        } else {
            Reason::Capacity
        }
    }
}

pub(super) fn snapshot(db: &Connection, sequence: i64, limit: NonZeroU32) -> Result<Wait> {
    db.query_row(STATUS, [sequence], |row| {
        Ok(Wait {
            position: row.get(0)?,
            depth: row.get(1)?,
            active: row.get(2)?,
            limit,
            deadline_remaining_ms: row.get(3)?,
        })
    })
}

const STATUS: &str = "
SELECT count(*) FILTER (WHERE reserved = 0 AND sequence <= ?1),
       count(*) FILTER (WHERE reserved = 0),
       count(*) FILTER (WHERE reserved = 1),
       max(deadline - heartbeat) FILTER (WHERE sequence = ?1 AND reserved = 0)
FROM tickets";
