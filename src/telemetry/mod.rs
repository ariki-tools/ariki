//! Local, private observability: completed events share one SQLite file.
//! Nothing leaves the machine. `ariki stats` reads it; the owner can also query it with sqlite3.

use crate::util::{data_path, now};
use rusqlite::{Connection, params};
use serde_json::Value;

pub(crate) mod activity;
mod checkouts;
mod stats;
mod storage;

pub use checkouts::{CheckoutStats, GitPhases, checkout_stats, git_phases, render_checkouts};
pub use stats::{EventStats, SessionStats, Stats, render, stats, stats_for};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS events (
  ts REAL NOT NULL, agent TEXT, event TEXT, repo TEXT, session TEXT,
  tool TEXT, decision TEXT, rule TEXT, duration_ms INTEGER, detail TEXT
);
CREATE INDEX IF NOT EXISTS events_ts ON events(ts);
CREATE TABLE IF NOT EXISTS sessions (
  session TEXT PRIMARY KEY, agent TEXT, repo TEXT, model TEXT,
  cost_usd REAL, input_tokens INTEGER, output_tokens INTEGER,
  cache_read_tokens INTEGER, context_pct REAL, lines_added INTEGER,
  lines_removed INTEGER, started REAL, updated REAL
);";

fn connect(timeout: std::time::Duration) -> rusqlite::Result<Connection> {
    let con = storage::open(&data_path(), true)?;
    con.busy_timeout(timeout)?;
    con.execute_batch(SCHEMA)?;
    Ok(con)
}

/// One row of the event log.
#[derive(Default)]
pub struct Record<'a> {
    pub agent: &'a str,
    pub event: &'a str,
    pub repo: &'a str,
    pub session: &'a str,
    pub tool: &'a str,
    pub decision: &'a str,
    pub rule: &'a str,
    pub duration_ms: u64,
    pub detail: &'a str,
}

// A storage failure must never override a hook decision or interrupt the status line.
fn write(sql: &str, values: impl rusqlite::Params) {
    // Keep a contended database off the interactive path. This budget applies
    // per SQLite busy wait, not to file I/O or the whole command.
    let _ = connect(std::time::Duration::from_millis(25)).and_then(|db| db.execute(sql, values));
}

/// Append an event when the project enables local telemetry.
pub fn record(r: &Record, enabled: bool) {
    if !enabled {
        return;
    }
    let detail: String = r.detail.chars().take(2000).collect();
    write(
        "INSERT INTO events VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            now(),
            r.agent,
            r.event,
            r.repo,
            r.session,
            r.tool,
            r.decision,
            r.rule,
            r.duration_ms as i64,
            detail
        ],
    );
}

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// Upsert the totals that the Claude Code status line receives.
pub fn snapshot_session(d: &Value, agent: &str, repo: &str) {
    let Some(sid) = d["session_id"].as_str() else {
        return;
    };
    let (cost, ctx) = (&d["cost"], &d["context_window"]);
    let sql = "INSERT INTO sessions VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?12)
        ON CONFLICT(session) DO UPDATE SET model=excluded.model, cost_usd=excluded.cost_usd,
        input_tokens=excluded.input_tokens, output_tokens=excluded.output_tokens,
        cache_read_tokens=excluded.cache_read_tokens, context_pct=excluded.context_pct,
        lines_added=excluded.lines_added, lines_removed=excluded.lines_removed, updated=excluded.updated";
    write(
        sql,
        params![
            sid,
            agent,
            repo,
            d["model"]["id"].as_str().unwrap_or(""),
            num(&cost["total_cost_usd"]),
            num(&ctx["total_input_tokens"]),
            num(&ctx["total_output_tokens"]),
            num(&ctx["current_usage"]["cache_read_input_tokens"]),
            num(&ctx["used_percentage"]),
            num(&cost["total_lines_added"]),
            num(&cost["total_lines_removed"]),
            now(),
        ],
    );
}
