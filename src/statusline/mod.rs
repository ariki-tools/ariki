//! Command-based status line: what the session costs, and whether the code is ready to ship.
//!
//! Line 1, the session: model · context used · cost · prompt cache hits · rate limits.
//! Line 2, the code: branch and changes · health grade (kimün) · last result of each gate.
//! It only reads caches; a stale score is refreshed in the background. With `--with`, the
//! user's own status line is shown first.

mod clients;
mod code;
use crate::adapters::Agent;
pub use clients::snippet;
mod session;

use crate::telemetry;
use crate::util::{data_dir, repo_root, run_with};
use serde_json::Value;
use std::path::Path;

pub(crate) const RESET: &str = "\x1b[0m";
pub(crate) const DIM: &str = "\x1b[2m";
pub(crate) const RED: &str = "\x1b[31m";
pub(crate) const YELLOW: &str = "\x1b[33m";
pub(crate) const GREEN: &str = "\x1b[32m";
pub(crate) const CYAN: &str = "\x1b[36m";

/// Green below `warn`, yellow below `bad`, red from there.
pub(crate) fn paint(value: f64, warn: f64, bad: f64, text: &str) -> String {
    let color = if value >= bad {
        RED
    } else if value >= warn {
        YELLOW
    } else {
        GREEN
    };
    format!("{color}{text}{RESET}")
}

pub(crate) fn join(parts: &[String]) -> String {
    parts.join(&format!(" {DIM}·{RESET} "))
}

fn snapshot_due(mark: &Path, root: Option<&Path>) -> bool {
    let recent = std::fs::metadata(mark)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 30));
    !recent
        && crate::config::load(root).is_ok_and(|cfg| cfg.telemetry.enabled)
        && std::fs::write(mark, "").is_ok()
}

/// Record the session's spend at most every 30 seconds.
fn throttled_snapshot(mut d: Value, root: Option<&Path>, agent: Agent) {
    let Some(id) = d["session_id"].as_str() else {
        return;
    };
    let mark = data_dir().join(format!("statusline-{}.last", agent.name()));
    if !snapshot_due(&mark, root) {
        return;
    }
    let repo = root
        .map(|r| r.to_string_lossy().into_owned())
        .unwrap_or_default();
    if agent != Agent::Claude {
        d["session_id"] = Value::String(format!("{}:{id}", agent.name()));
    }
    telemetry::snapshot_session(&d, agent.name(), &repo);
}

/// The user's own status line, given the same input; nothing if it fails or is slow.
fn theirs(command: &str, input: &str) -> Option<String> {
    let out = run_with(&["sh", "-c", command], None, Some(input), 2);
    (out.ok() && !out.text.is_empty()).then_some(out.text)
}

pub fn main(input: &str, with: Option<&str>) -> i32 {
    render(input, with, Agent::Claude)
}

pub fn render(input: &str, with: Option<&str>, agent: Agent) -> i32 {
    let d: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let cwd = d["workspace"]["current_dir"]
        .as_str()
        .or(d["cwd"].as_str())
        .map(Path::new)
        .map(Path::to_path_buf);
    let cwd = cwd.unwrap_or_else(|| std::env::current_dir().unwrap_or_default());
    let root = repo_root(&cwd);
    let mut lines: Vec<String> = with.and_then(|c| theirs(c, input)).into_iter().collect();
    lines.push(session::line(&d));
    if let Some(root) = &root {
        lines.push(code::line(root));
    }
    println!("{}", lines.join("\n"));
    throttled_snapshot(d, root.as_deref(), agent);
    0
}

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
