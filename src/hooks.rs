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
use crate::stop::on_stop;
use crate::telemetry::{self, Record};
use crate::util::{cap, now, repo_root, spawn_background};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// What to answer the CLI, plus what to log.
pub struct Outcome {
    pub answer: Option<Value>,
    pub decision: String,
    pub rule: String,
}

impl Outcome {
    pub(crate) fn new(answer: Option<Value>, decision: &str, rule: &str) -> Self {
        Self {
            answer,
            decision: decision.into(),
            rule: rule.into(),
        }
    }

    pub(crate) fn skip(why: &str) -> Self {
        Self::new(None, "skip", why)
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
    crate::index::in_background(root, cfg);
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
        return Outcome::new(None, "ok", "");
    }
    let text = cap(
        &format!(
            "ariki found problems in what you just wrote; fix them now:\n{}",
            res.problems.join("\n")
        ),
        cfg.hooks.max_feedback_lines,
    );
    Outcome::new(
        adapters::answer_feedback(agent, Kind::PostEdit, &text),
        "fail",
        "edit.check",
    )
}

fn on_baseline(root: &Path, ev: &Event) -> Outcome {
    if session::ensure_baseline(root, &ev.session) {
        Outcome::new(None, "ok", "")
    } else {
        Outcome::skip("could not record session baseline")
    }
}

pub fn decide(agent: Agent, kind: Kind, ev: &Event, root: Option<&Path>, cfg: &Config) -> Outcome {
    if kind == Kind::PreTool {
        return on_pre_tool(agent, ev, cfg);
    }
    let Some(root) = root else {
        return Outcome::skip("not a git repository");
    };
    match kind {
        Kind::Baseline => on_baseline(root, ev),
        Kind::SessionStart => on_session_start(agent, ev, root, cfg),
        Kind::PostEdit => on_post_edit(agent, ev, root, cfg),
        _ => on_stop(agent, ev, root, cfg),
    }
}

fn event_root(ev: &Event) -> Option<PathBuf> {
    let cwd = match ev.cwd.as_str() {
        "" => std::env::current_dir().ok()?,
        path => PathBuf::from(path),
    };
    repo_root(&cwd)
}

/// Entry point: read the CLI's JSON, decide, answer. Fails open on ariki's own errors.
pub fn main(agent: Agent, kind: Kind, input: &str) -> i32 {
    let started = now();
    let data: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let ev = adapters::parse(agent, &data);
    let root = event_root(&ev);
    let cfg = config::load(root.as_deref()).unwrap_or_else(|err| {
        eprintln!("ariki: {err} (using defaults)");
        Config::default()
    });
    if matches!(kind, Kind::SessionStart | Kind::Baseline) && data.is_object() {
        crate::updates::schedule();
    }
    let out = decide(agent, kind, &ev, root.as_deref(), &cfg);
    if let Some(answer) = &out.answer {
        println!("{answer}");
    }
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
        detail: input_diagnostic(&data),
    };
    telemetry::activity::record_hook(&record, cfg.telemetry.enabled);
    0
}

fn input_diagnostic(data: &Value) -> &'static str {
    if data.is_object() {
        ""
    } else {
        "invalid-hook-input"
    }
}
