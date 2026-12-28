//! Reconcile abandoned reservations without trusting their age. All process
//! probes run outside SQLite. A changed snapshot never authorizes deletion.

use super::Queue;
use super::clock::Clock;
use super::owner::{self, Presence};
use super::process::{Group, Leader};
use rusqlite::Result;

#[derive(Default, Debug, PartialEq, serde::Serialize)]
pub struct Recovery {
    pub released: usize,
    pub active: usize,
    pub uncertain: usize,
    pub changed: usize,
}

#[path = "candidate.rs"]
mod candidate;
use candidate::{Candidate, retire, snapshot};

impl Queue {
    /// Run explicitly when capacity appears stranded. No waiting ticket,
    /// supervisor or worker is signaled by this operation.
    pub fn recover(&mut self) -> Result<Recovery> {
        let (mut report, abandoned) = inspect(snapshot(&self.0)?);
        if !abandoned.is_empty() {
            report.released = self.write(|db| retire(db, &abandoned))?;
            report.changed = abandoned.len() - report.released;
        }
        Ok(report)
    }
}

fn inspect(candidates: Vec<Candidate>) -> (Recovery, Vec<Candidate>) {
    let boot = Clock::open()
        .and_then(|clock| clock.now())
        .map(|time| time.boot);
    let scope = owner::scope();
    let mut report = Recovery::default();
    let mut abandoned = Vec::new();
    for row in candidates {
        match row.inspect(boot, scope) {
            Presence::Live => report.active += 1,
            Presence::Unknown => report.uncertain += 1,
            Presence::Gone => abandoned.push(row),
        }
    }
    (report, abandoned)
}

impl Candidate {
    fn inspect(&self, boot: Option<[u8; 16]>, scope: Option<i64>) -> Presence {
        if boot != Some(self.boot) || scope != Some(self.scope) {
            return Presence::Unknown;
        }
        let supervisor = owner::presence(self.supervisor, self.birth);
        match (supervisor, self.leader) {
            (Presence::Gone, Some(leader)) => job_presence(leader),
            _ => supervisor,
        }
    }
}

fn job_presence(leader: Leader) -> Presence {
    match owner::presence(leader.pid, leader.started) {
        Presence::Gone => group_presence(leader.group()),
        result => result,
    }
}

fn group_presence(group: Group) -> Presence {
    match group {
        Group::Empty => Presence::Gone,
        Group::Present => Presence::Live,
        Group::Unknown => Presence::Unknown,
    }
}

#[path = "schedule.rs"]
mod schedule;
pub(super) use schedule::Schedule;

#[cfg(test)]
#[path = "recovery_test.rs"]
mod tests;
