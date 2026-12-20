//! Local, private observability: every hook, gate and review lands in one SQLite file.
//! Nothing leaves the machine. `ariki stats` reads it; anyone can query it with sqlite3.

use crate::util::{data_dir, now};
use rusqlite::{Connection, params};
use serde_json::Value;

pub(crate) mod activity;
mod stats;

pub use stats::{EventStats, SessionStats, Stats, render, stats};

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

pub(crate) fn connect() -> rusqlite::Result<Connection> {
    let con = Connection::open(data_dir().join("ariki.db"))?;
    con.busy_timeout(std::time::Duration::from_secs(2))?;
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

/// Append an event. Observability must never break the agent, so errors are dropped.
pub fn record(r: &Record, enabled: bool) {
    if !enabled {
        return;
    }
    let detail: String = r.detail.chars().take(2000).collect();
    let _ = connect().and_then(|con| {
        con.execute(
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
        )
    });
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
    let _ = connect().and_then(|con| {
        con.execute(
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
        )
    });
}
