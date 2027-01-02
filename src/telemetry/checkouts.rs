//! Report completed events by caller-selected checkout. Session totals can span checkouts.
mod duration;
mod journal;
mod phases;
pub use phases::{GitPhases, git_phases};
mod reader;
mod render;
use super::data_path;
use duration::Durations;
use journal::open_reader;
use reader::read_events;
pub use render::render_checkouts;
use rusqlite::{Connection, Result};
use serde::Serialize;

#[derive(Serialize)]
pub struct CheckoutStats {
    schema_version: u8,
    days: u32,
    checkouts: Vec<Checkout>,
}

#[derive(Default, Serialize)]
struct Checkout {
    alias: String,
    events: usize,
    git_events: usize,
    agent_events: usize,
    other_events: usize,
    decisions: Decisions,
    duration_ms: Durations,
}

#[derive(Default, Serialize)]
struct Decisions {
    allow: usize,
    ask: usize,
    deny: usize,
    block: usize,
    ok: usize,
    fail: usize,
    skip: usize,
    gave_up: usize,
    other: usize,
}

impl Decisions {
    fn count(&mut self, decision: &str) {
        let counter = match decision {
            "allow" => &mut self.allow,
            "ask" => &mut self.ask,
            "deny" => &mut self.deny,
            "block" => &mut self.block,
            "ok" => &mut self.ok,
            "fail" => &mut self.fail,
            "skip" => &mut self.skip,
            "gave-up" => &mut self.gave_up,
            _ => &mut self.other,
        };
        *counter += 1;
    }
}

impl Checkout {
    fn record(&mut self, agent: &str, decision: &str, ms: i64) {
        self.events += 1;
        match agent {
            "git" => self.git_events += 1,
            "codex" | "claude" | "cursor" | "agy" => self.agent_events += 1,
            _ => self.other_events += 1,
        }
        self.decisions.count(decision);
        self.duration_ms.record(ms);
    }
}

/// Callers supply unique, display-safe aliases and unique, verified absolute Git roots.
/// An unavailable database is an error. A valid database can have zero matching events.
pub fn checkout_stats(days: u32, roots: &[(String, String)]) -> Result<CheckoutStats> {
    let db = open_reader(&data_path())?;
    collect(&db, days, roots)
}

fn collect(db: &Connection, days: u32, roots: &[(String, String)]) -> Result<CheckoutStats> {
    let mut checkouts: Vec<_> = roots
        .iter()
        .map(|(alias, _)| Checkout {
            alias: alias.clone(),
            ..Checkout::default()
        })
        .collect();
    read_events(db, roots, &mut checkouts, days)?;
    for entry in &mut checkouts {
        entry.duration_ms.summarize();
    }
    Ok(CheckoutStats {
        schema_version: 1,
        days,
        checkouts,
    })
}

#[cfg(test)]
#[path = "checkouts_test.rs"]
mod tests;
