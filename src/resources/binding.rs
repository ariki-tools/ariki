//! Bind once. Neither an unbound handle nor a reused PID may release this row.

use super::super::{clock::Clock, owner, process::Leader};
use super::{Failure, Queue, Reservation};
use rusqlite::params;

pub(super) struct Binding {
    pub leader: Leader,
    boot: [u8; 16],
    supervisor: (i32, i64, i64),
}

impl Binding {
    pub fn inspect(pid: u32) -> Option<Self> {
        let leader = Leader::inspect(pid)?;
        let boot = Clock::open()?.now()?.boot;
        Some(Self {
            leader,
            boot,
            supervisor: owner::current()?,
        })
    }

    pub fn bind(&self, queue: &mut Queue, slot: &Reservation) -> Result<(), Failure> {
        match queue.write(|db| self.change(db, slot, BIND)) {
            Ok(1) => Ok(()),
            Ok(_) => Err(Failure::Ownership),
            Err(_) => Err(Failure::Storage),
        }
    }

    pub fn finish(&self, db: &rusqlite::Connection, slot: &Reservation) -> rusqlite::Result<usize> {
        self.change(db, slot, FINISH)
    }

    fn change(
        &self,
        db: &rusqlite::Connection,
        slot: &Reservation,
        sql: &str,
    ) -> rusqlite::Result<usize> {
        let ticket = &slot.0;
        let (pid, birth, scope) = self.supervisor;
        let args = params![
            ticket.sequence,
            ticket.owner,
            self.boot,
            self.leader.pid,
            self.leader.started,
            pid,
            birth,
            scope
        ];
        db.execute(sql, args)
    }
}

const BIND: &str = "
UPDATE tickets SET leader = ?4, started = ?5
WHERE sequence = ?1 AND owner = ?2 AND boot = ?3 AND reserved = 1 AND leader IS NULL
AND supervisor = ?6 AND birth = ?7 AND scope = ?8";

const FINISH: &str = "
DELETE FROM tickets WHERE sequence = ?1 AND owner = ?2 AND boot = ?3
AND reserved = 1 AND leader = ?4 AND started = ?5
AND supervisor = ?6 AND birth = ?7 AND scope = ?8";
