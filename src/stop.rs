//! The Stop hook: when an agent says it is done, gate what its session changed, then name
//! once the calls the change left behind. Blocked stops in a row are budgeted, so a gate
//! never traps an agent.

use crate::adapters::{self, Agent, Event, Kind};
use crate::config::Config;
use crate::gates;
use crate::hooks::Outcome;
use crate::session;
use crate::util::{cap, read_json, state_dir};
use serde_json::json;
use std::path::Path;

const STOP_BUDGET: u64 = 3;

/// Count blocked stops in a row per session; past the budget the agent is let go.
fn within_stop_budget(root: &Path, session: &str) -> bool {
    let path = state_dir(root).join("stop-attempts.json");
    let mut data = read_json(&path);
    let n = data[session].as_u64().unwrap_or(0) + 1;
    data[session] = json!(n);
    let _ = std::fs::write(path, data.to_string());
    n <= STOP_BUDGET
}

fn reset_stop_budget(root: &Path, session: &str) {
    let path = state_dir(root).join("stop-attempts.json");
    let mut data = read_json(&path);
    if let Some(map) = data.as_object_mut() {
        map.remove(session);
        let _ = std::fs::write(path, data.to_string());
    }
}

/// The session's own changes, or why the stop is not gated.
fn stop_scope(ev: &Event, root: &Path) -> Result<Vec<String>, &'static str> {
    if ev.read_only {
        return Err("plan mode: the session cannot edit");
    }
    match session::changed_since_start(root, &ev.session) {
        Some(files) if files.is_empty() => Err("the session changed nothing"),
        Some(files) => Ok(files),
        None => {
            session::record_baseline(root, &ev.session);
            Err("no baseline for this session: gating its changes from now on")
        }
    }
}

/// Hand `text` back to the agent so it keeps working before it finishes.
fn block_stop(agent: Agent, cfg: &Config, text: &str, rule: &str) -> Outcome {
    let text = cap(text, cfg.hooks.max_feedback_lines);
    Outcome::new(
        adapters::answer_feedback(agent, Kind::Stop, &text),
        "block",
        rule,
    )
}

/// The gates passed: name once the calls the change left behind, then let the agent finish.
fn graph_stop(agent: Agent, ev: &Event, root: &Path, cfg: &Config, files: &[String]) -> Outcome {
    let notice = gates::graph_notice(root, cfg, &ev.session, files);
    let Some(notice) = notice.filter(|_| within_stop_budget(root, &ev.session)) else {
        reset_stop_budget(root, &ev.session);
        return Outcome::new(None, "ok", "");
    };
    let text = format!(
        "ariki graph: your change reaches code it did not touch. Check that these calls still fit (fix them if not), then finish:\n{notice}"
    );
    block_stop(agent, cfg, &text, "stop.graph")
}

pub(crate) fn on_stop(agent: Agent, ev: &Event, root: &Path, cfg: &Config) -> Outcome {
    if !cfg.hooks.stop_gate {
        return Outcome::skip("");
    }
    let files = match stop_scope(ev, root) {
        Ok(files) => files,
        Err(why) => return Outcome::skip(why),
    };
    let res = gates::session_changes(root, cfg, &files);
    if res.ok() {
        return graph_stop(agent, ev, root, cfg, &files);
    }
    if !within_stop_budget(root, &ev.session) {
        return Outcome::new(None, "gave-up", "stop.budget");
    }
    let text = format!(
        "ariki gate: your changes are not ready to commit. Fix these, then finish:\n{}",
        res.problems.join("\n")
    );
    block_stop(agent, cfg, &text, "stop.gate")
}
