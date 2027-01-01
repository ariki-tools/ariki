//! `ariki stats`: what the hooks and gates did, how long they took, what sessions cost.

use super::connect;
use crate::util::now;
use rusqlite::Connection;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Default)]
pub struct EventStats {
    pub count: u64,
    pub blocked: u64,
    pub p50_ms: u64,
    pub p95_ms: u64,
    #[serde(skip)]
    durations: Vec<u64>,
}

#[derive(Serialize)]
pub struct SessionStats {
    pub agent: String,
    pub model: String,
    pub repo: String,
    pub sessions: u64,
    pub cost_usd: f64,
    pub lines_added: f64,
    pub usd_per_100_lines: Option<f64>,
}

#[derive(Serialize)]
pub struct Stats {
    pub days: u32,
    pub events: BTreeMap<String, EventStats>,
    pub rules: Vec<(String, u64)>,
    pub sessions: Vec<SessionStats>,
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    let idx = ((sorted.len() as f64) * p) as usize;
    sorted
        .get(idx.min(sorted.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0)
}

const BLOCKING: [&str; 4] = ["deny", "block", "fail", "ask"];

fn aggregate(
    rows: Vec<(String, String, String, String, u64)>,
) -> (BTreeMap<String, EventStats>, Vec<(String, u64)>) {
    let mut events: BTreeMap<String, EventStats> = BTreeMap::new();
    let mut rules: BTreeMap<String, u64> = BTreeMap::new();
    for (agent, event, decision, rule, dur) in rows {
        let slot = events.entry(format!("{agent}:{event}")).or_default();
        slot.count += 1;
        slot.blocked += u64::from(BLOCKING.contains(&decision.as_str()));
        // 0 means not recorded: Git gates before this was measured.
        slot.durations.extend((dur > 0).then_some(dur));
        if !rule.is_empty() {
            *rules.entry(rule).or_default() += 1;
        }
    }
    for slot in events.values_mut() {
        slot.durations.sort_unstable();
        slot.p50_ms = percentile(&slot.durations, 0.5);
        slot.p95_ms = percentile(&slot.durations, 0.95);
    }
    let mut rules: Vec<_> = rules.into_iter().collect();
    rules.sort_by_key(|r| std::cmp::Reverse(r.1));
    (events, rules)
}

fn session_stats(
    con: &Connection,
    since: f64,
    repo: Option<&str>,
) -> rusqlite::Result<Vec<SessionStats>> {
    let mut stmt = con.prepare(
        "SELECT agent, model, repo, COUNT(*), SUM(cost_usd), SUM(lines_added) FROM sessions
         WHERE updated >= ?1 AND (?2 IS NULL OR repo = ?2 COLLATE BINARY)
         GROUP BY agent, model, repo ORDER BY SUM(cost_usd) DESC",
    )?;
    let rows = stmt.query_map((since, repo), |r| {
        let (cost, added): (f64, f64) = (r.get(4)?, r.get(5)?);
        let repo: String = r.get(2)?;
        Ok(SessionStats {
            agent: r.get(0)?,
            model: r.get(1)?,
            repo: repo.rsplit('/').next().unwrap_or("").to_string(),
            sessions: r.get::<_, i64>(3)? as u64,
            cost_usd: (cost * 100.0).round() / 100.0,
            lines_added: added,
            usd_per_100_lines: (added > 0.0)
                .then(|| (100.0 * cost / added * 100.0).round() / 100.0),
        })
    })?;
    rows.collect()
}

pub fn stats(days: u32) -> rusqlite::Result<Stats> {
    stats_for(days, None)
}

/// Filter by the stored Git root before aggregation. None keeps all local history in the window.
pub fn stats_for(days: u32, repo: Option<&str>) -> rusqlite::Result<Stats> {
    let since = now() - f64::from(days) * 86400.0;
    let con = connect(std::time::Duration::from_secs(2))?;
    let mut stmt = con.prepare(
        "SELECT agent, event, IFNULL(decision,''), IFNULL(rule,''), IFNULL(duration_ms,0) FROM events
         WHERE ts >= ?1 AND (?2 IS NULL OR repo = ?2 COLLATE BINARY)",
    )?;
    let rows = stmt
        .query_map((since, repo), |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get::<_, i64>(4)? as u64,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let (events, rules) = aggregate(rows);
    Ok(Stats {
        days,
        events,
        rules,
        sessions: session_stats(&con, since, repo)?,
    })
}

pub fn render(s: &Stats) -> String {
    let mut out = vec![
        format!("ariki · last {} days", s.days),
        String::new(),
        "Hooks and gates".into(),
    ];
    out.push(format!(
        "  {:32} {:>6} {:>8} {:>7} {:>7}",
        "agent:event", "runs", "blocked", "p50 ms", "p95 ms"
    ));
    for (k, v) in &s.events {
        out.push(format!(
            "  {k:32} {:>6} {:>8} {:>7} {:>7}",
            v.count, v.blocked, v.p50_ms, v.p95_ms
        ));
    }
    if !s.rules.is_empty() {
        out.extend(["".into(), "What fired most (rule → times)".into()]);
        out.extend(
            s.rules
                .iter()
                .take(15)
                .map(|(r, n)| format!("  {r:40} {n:>5}")),
        );
    }
    if !s.sessions.is_empty() {
        out.extend(["".into(), "Spend (from the status line)".into()]);
        out.push(format!(
            "  {:8} {:22} {:18} {:>3} {:>8} {:>11}",
            "agent", "model", "repo", "n", "USD", "$/100 lines"
        ));
        out.extend(s.sessions.iter().map(session_line));
    }
    out.join("\n")
}

fn session_line(x: &SessionStats) -> String {
    let per = x
        .usd_per_100_lines
        .map_or("-".to_string(), |p| format!("{p:.2}"));
    format!(
        "  {:8} {:22.22} {:18.18} {:>3} {:>8.2} {per:>11}",
        x.agent, x.model, x.repo, x.sessions, x.cost_usd
    )
}

#[cfg(test)]
#[path = "stats_test.rs"]
mod tests;
