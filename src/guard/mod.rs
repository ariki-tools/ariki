//! Rules checked before an agent runs a shell command.
//!
//! The point is not to sandbox the agent (that is the CLI's sandbox, or a security layer
//! such as Sage): it is to keep it from skipping the quality gates or destroying work.

mod git;
mod queued;
mod shell;

use crate::config::Config;
use regex::Regex;
use std::sync::LazyLock;

pub use shell::is_secret_path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Decision {
    Allow,
    Ask,
    Deny,
}

impl Decision {
    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Allow => "allow",
            Decision::Ask => "ask",
            Decision::Deny => "deny",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Verdict {
    pub decision: Decision,
    pub rule: String,
    pub reason: String,
}

impl Verdict {
    pub fn allow() -> Self {
        Self::new(Decision::Allow, "", "")
    }

    fn new(decision: Decision, rule: &str, reason: &str) -> Self {
        Self {
            decision,
            rule: rule.into(),
            reason: reason.into(),
        }
    }

    fn deny(rule: &str, reason: &str) -> Option<Self> {
        Some(Self::new(Decision::Deny, rule, reason))
    }
}

fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid built-in pattern")
}

static SEGMENTS: LazyLock<Regex> = LazyLock::new(|| re(r"\|\||&&|;|\n|\|"));

fn extra_rule(command: &str, cfg: &Config) -> Option<Verdict> {
    let matches = |p: &&String| Regex::new(p).is_ok_and(|r| r.is_match(command));
    let pattern = cfg.guard.extra_deny.iter().find(matches)?;
    Verdict::deny(
        "guard.extra-deny",
        &format!("Blocked by .ariki.toml rule: {pattern}"),
    )
}

/// Rules for one command of the line (between ;, &&, || and pipes).
fn one_segment(command: &str, seg: &str, cfg: &Config) -> Option<Verdict> {
    let sub = git::subcommand(seg);
    let skip = || {
        cfg.guard
            .block_no_verify
            .then(|| git::no_verify(command, seg, &sub))
            .flatten()
    };
    skip()
        .or_else(|| git::force_push(&sub, cfg))
        .or_else(|| shell::rm_precious(seg))
        .or_else(|| shell::destructive(seg, cfg))
}

/// The most severe verdict any rule gives this command line.
pub fn check_command(command: &str, cfg: &Config) -> Verdict {
    let raw = evaluate(command, cfg);
    // A backslash inside a comment can leave the next line independent.
    // Never discard a denial from the original command.
    if !command.contains("\\\n") || raw.decision == Decision::Deny {
        return raw;
    }
    let joined = evaluate(&command.replace("\\\n", ""), cfg);
    if joined.decision > raw.decision {
        joined
    } else {
        raw
    }
}

fn evaluate(command: &str, cfg: &Config) -> Verdict {
    if let Some(own) = extra_rule(command, cfg) {
        return own;
    }
    let segments = SEGMENTS
        .split(command)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let per_segment = segments.flat_map(|seg| {
        one_segment(command, seg, cfg)
            .into_iter()
            .chain(queued::check(seg, cfg))
    });
    per_segment
        .chain(shell::whole_line(command, cfg))
        .max_by_key(|v| v.decision)
        .unwrap_or_else(Verdict::allow)
}

#[cfg(test)]
#[path = "rules_test.rs"]
mod tests;
