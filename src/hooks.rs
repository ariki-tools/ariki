//! One dispatcher for every agent CLI: `ariki hook <agent> <event>`.
//!
//! The adapter turns the CLI's JSON into an Event, the policy below decides, and the
//! adapter writes the answer that CLI understands. Policy lives here, dialects do not.

use crate::adapters::{self, Agent, Event, Kind};
use crate::briefing;
use crate::config::{self, Config};
use crate::gates;
use crate::guard::{self, Verdict};
use crate::session;
use crate::telemetry::{self, Record};
use crate::util::{cap, now, read_json, repo_root, spawn_background, state_dir};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// What to answer the CLI, plus what to log.
pub struct Outcome {
    pub answer: Option<Value>,
    pub decision: String,
    pub rule: String,
}

impl Outcome {
    fn new(answer: Option<Value>, decision: &str, rule: &str) -> Self {
        Self {
            answer,
            decision: decision.into(),
            rule: rule.into(),
        }
    }

    fn skip(why: &str) -> Self {
        Self::new(None, "skip", why)
    }
}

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

fn relative(root: &Path, path: &str) -> Option<String> {
    let p = Path::new(path);
    if !p.is_absolute() {
        return Some(path.to_string());
    }
    let canon = |q: &Path| q.canonicalize().unwrap_or_else(|_| q.to_path_buf());
    canon(p)
        .strip_prefix(canon(root))
        .ok()
        .map(|r| r.to_string_lossy().into_owned())
}

fn on_pre_tool(agent: Agent, ev: &Event, cfg: &Config) -> Outcome {
    let v = if ev.command.is_empty() {
        Verdict::allow()
    } else {
        guard::check_command(&ev.command, cfg)
    };
    Outcome::new(
        adapters::answer_pre_tool(agent, &v),
        v.decision.as_str(),
        &v.rule,
    )
}

fn on_session_start(agent: Agent, ev: &Event, root: &Path, cfg: &Config) -> Outcome {
    session::record_baseline(root, &ev.session);
    if cfg.worktree.sync_on_start {
        spawn_background(&["wt", "sync-base"], root);
    }
    if !cfg.hooks.session_context {
        return Outcome::skip("");
    }
    Outcome::new(
        adapters::answer_feedback(
            agent,
            Kind::SessionStart,
            &briefing::session_context(root, cfg),
        ),
        "context",
        "",
    )
}

fn on_post_edit(agent: Agent, ev: &Event, root: &Path, cfg: &Config) -> Outcome {
    if !cfg.hooks.post_edit {
        return Outcome::skip("");
    }
    let files: Vec<String> = ev.files.iter().filter_map(|f| relative(root, f)).collect();
    let res = gates::edit_checks(root, &files, cfg);
    if res.ok() {
        return Outcome::new(None, "ok", &files.join(","));
    }
    let text = cap(
        &format!(
            "ariki found problems in what you just wrote; fix them now:\n{}",
            res.problems.join("\n")
        ),
        cfg.hooks.max_feedback_lines,
    );
    let rule = format!("edit.{}", files.first().map_or("", String::as_str));
    Outcome::new(
        adapters::answer_feedback(agent, Kind::PostEdit, &text),
        "fail",
        &rule,
    )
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

fn on_stop(agent: Agent, ev: &Event, root: &Path, cfg: &Config) -> Outcome {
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

pub fn decide(agent: Agent, kind: Kind, ev: &Event, root: Option<&Path>, cfg: &Config) -> Outcome {
    if kind == Kind::PreTool {
        return on_pre_tool(agent, ev, cfg);
    }
    let Some(root) = root else {
        return Outcome::skip("not a git repository");
    };
    match kind {
        Kind::SessionStart => on_session_start(agent, ev, root, cfg),
        Kind::PostEdit => on_post_edit(agent, ev, root, cfg),
        _ => on_stop(agent, ev, root, cfg),
    }
}

/// Entry point: read the CLI's JSON, decide, answer. Fails open on ariki's own errors.
pub fn main(agent: Agent, kind: Kind, input: &str) -> i32 {
    let started = now();
    let data: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let ev = adapters::parse(agent, &data);
    let cwd = if ev.cwd.is_empty() {
        std::env::current_dir().unwrap_or_default()
    } else {
        PathBuf::from(&ev.cwd)
    };
    let root = repo_root(&cwd);
    let cfg = config::load(root.as_deref()).unwrap_or_else(|err| {
        eprintln!("ariki: {err} (using defaults)");
        Config::default()
    });
    let out = decide(agent, kind, &ev, root.as_deref(), &cfg);
    if let Some(answer) = &out.answer {
        println!("{answer}");
    }
    let flagged = matches!(out.decision.as_str(), "deny" | "ask");
    let repo = root
        .as_deref()
        .map(|r| r.to_string_lossy().into_owned())
        .unwrap_or_default();
    let record = Record {
        agent: agent.name(),
        event: kind.name(),
        repo: &repo,
        session: &ev.session,
        tool: &ev.tool,
        decision: &out.decision,
        rule: &out.rule,
        duration_ms: ((now() - started) * 1000.0) as u64,
        detail: if flagged { &ev.command } else { "" },
    };
    telemetry::record(&record, cfg.telemetry.enabled);
    0
}
