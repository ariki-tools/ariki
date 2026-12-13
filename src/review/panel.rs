//! The panel: the same prompt to every reviewer CLI, headless and read-only, in parallel.

use super::Tier;
use crate::adapters::Agent;
use crate::config::{Config, Review};
use crate::telemetry::{self, Record};
use crate::util::{now, run_with, state_dir};
use std::path::{Path, PathBuf};

const PROMPT: &str =
    "You are a senior reviewer. Review ONLY the diff below for defects that matter:
security (injection, secrets, authz, unsafe deserialization), correctness (logic, edge
cases, concurrency, error handling), performance (N+1, quadratic loops, needless I/O),
maintainability (complexity, duplication, misleading names) and token cost when the code
calls a model. Static analysis already ran; do not repeat style nits.

Answer one finding per line, most severe first, exactly:
SEVERITY path:line — problem — fix
with SEVERITY in CRITICAL, HIGH, MEDIUM, LOW. If nothing matters, answer exactly: LGTM

Static context:
{context}

Diff:
{diff}
";

const SEVERITIES: [&str; 4] = ["LOW", "MEDIUM", "HIGH", "CRITICAL"];

pub(super) fn prompt(context: &str, diff: &str) -> String {
    let context = if context.is_empty() {
        "(none)"
    } else {
        context
    };
    PROMPT.replace("{context}", context).replace("{diff}", diff)
}

/// Headless, read-only invocation of each CLI.
pub fn command(agent: Agent, model: &str, prompt: &str) -> Vec<String> {
    let base: &[&str] = match agent {
        Agent::Claude => &[
            "claude",
            "-p",
            prompt,
            "--permission-mode",
            "plan",
            "--output-format",
            "text",
        ],
        Agent::Codex => &[
            "codex",
            "exec",
            "--sandbox",
            "read-only",
            "--skip-git-repo-check",
            prompt,
        ],
        Agent::Agy => &[
            "agy",
            "-p",
            prompt,
            "--mode",
            "plan",
            "--output-format",
            "text",
        ],
        Agent::Cursor => &["cursor-agent", "-p", prompt, "--output-format", "text"],
    };
    let flag = if agent == Agent::Codex {
        "-m"
    } else {
        "--model"
    };
    let model_args: &[&str] = if model.is_empty() {
        &[]
    } else {
        &[flag, model]
    };
    base.iter()
        .chain(model_args)
        .map(|s| s.to_string())
        .collect()
}

fn severity_of(line: &str) -> Option<&'static str> {
    let word = line
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .split_whitespace()
        .next()?;
    SEVERITIES.iter().find(|s| **s == word).copied()
}

/// Count of findings per severity, most severe first.
pub fn severities(text: &str) -> Vec<(&'static str, usize)> {
    let found: Vec<&str> = text.lines().filter_map(severity_of).collect();
    let count = |s: &'static str| (s, found.iter().filter(|f| **f == s).count());
    SEVERITIES
        .iter()
        .rev()
        .map(|s| count(s))
        .filter(|(_, n)| *n > 0)
        .collect()
}

pub(super) fn blocking(sev: &[(&str, usize)], block_on: &str) -> bool {
    let rank = |s: &str| SEVERITIES.iter().position(|x| x.eq_ignore_ascii_case(s));
    let limit = rank(block_on).unwrap_or(SEVERITIES.len());
    sev.iter().any(|(s, _)| rank(s).is_some_and(|i| i >= limit))
}

struct Answer {
    agent: Agent,
    code: i32,
    text: String,
    secs: f64,
}

fn ask(agent: Agent, root: &Path, prompt: &str, deep: bool, cfg: &Review, outdir: &Path) -> Answer {
    let started = now();
    let cmd = command(agent, &cfg.model(agent.name(), deep), prompt);
    let argv: Vec<&str> = cmd.iter().map(String::as_str).collect();
    let out = run_with(&argv, Some(root), None, cfg.timeout);
    let _ = std::fs::write(outdir.join(format!("{}.md", agent.name())), &out.text);
    Answer {
        agent,
        code: out.code,
        text: out.text,
        secs: now() - started,
    }
}

fn ask_all(
    root: &Path,
    agents: &[Agent],
    deep: bool,
    prompt: &str,
    cfg: &Review,
) -> (Vec<Answer>, PathBuf) {
    let outdir = state_dir(root)
        .join("reviews")
        .join(format!("{}", now() as u64));
    let _ = std::fs::create_dir_all(&outdir);
    let answers = std::thread::scope(|scope| {
        let outdir = &outdir;
        let handles: Vec<_> = agents
            .iter()
            .map(|&a| scope.spawn(move || ask(a, root, prompt, deep, cfg, outdir)))
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    (answers, outdir)
}

fn verdict(a: &Answer, sev: &[(&str, usize)]) -> String {
    if a.code != 0 {
        return format!("error (exit {})", a.code);
    }
    if !sev.is_empty() {
        return sev
            .iter()
            .map(|(s, n)| format!("{n} {s}"))
            .collect::<Vec<_>>()
            .join(", ");
    }
    (if a.text.trim().ends_with("LGTM") {
        "LGTM"
    } else {
        "no structured findings"
    })
    .into()
}

fn findings(a: &Answer) -> Vec<String> {
    let lines: Vec<String> = a
        .text
        .lines()
        .filter(|l| severity_of(l).is_some())
        .take(15)
        .map(|l| format!("  {}", l.trim()))
        .collect();
    if lines.is_empty() {
        return lines;
    }
    std::iter::once(format!("\n  [{}]", a.agent.name()))
        .chain(lines)
        .collect()
}

fn log(a: &Answer, blocks: bool, tier: Tier, root: &Path, cfg: &Config) {
    let (repo, rule, detail) = (
        root.to_string_lossy(),
        format!("review.{tier:?}").to_lowercase(),
        format!("{:?}", severities(&a.text)),
    );
    let decision = if blocks { "fail" } else { "ok" };
    let duration_ms = (a.secs * 1000.0) as u64;
    let record = Record {
        agent: a.agent.name(),
        event: "review",
        repo: &repo,
        decision,
        rule: &rule,
        duration_ms,
        detail: &detail,
        ..Record::default()
    };
    telemetry::record(&record, cfg.telemetry.enabled);
}

/// Ask every agent; (passes, report lines).
pub(super) fn review(
    root: &Path,
    agents: &[Agent],
    tier: Tier,
    prompt: &str,
    cfg: &Config,
) -> (bool, Vec<String>) {
    let (answers, outdir) = ask_all(root, agents, tier == Tier::Panel, prompt, &cfg.review);
    let mut passes = true;
    let mut lines = vec![];
    for a in &answers {
        let sev = severities(&a.text);
        let blocks = blocking(&sev, &cfg.review.block_on);
        passes &= !blocks;
        lines.push(format!(
            "  {:7} {:5.1}s  {}",
            a.agent.name(),
            a.secs,
            verdict(a, &sev)
        ));
        log(a, blocks, tier, root, cfg);
    }
    lines.extend(answers.iter().flat_map(findings));
    lines.push(format!("\n  full answers: {}", outdir.display()));
    (passes, lines)
}

#[cfg(test)]
#[path = "panel_test.rs"]
mod tests;
