//! Tier 2: full kimün against the base of the push, plus the project's own lint and tests.

use super::save_status;
use crate::checks::Findings;
use crate::config::{Config, Gate};
use crate::util::{git, has_head, now, run, run_project, tail, which};
use std::path::Path;

const ZERO: &str = "0000000000000000000000000000000000000000";
const DEFAULT_BRANCHES: [&str; 5] = [
    "origin/HEAD",
    "origin/main",
    "origin/master",
    "main",
    "master",
];

fn merge_base(root: &Path, rev: &str, refs: &[&str]) -> Option<String> {
    refs.iter()
        .map(|r| git(&["merge-base", rev, r], root))
        .find(|b| !b.is_empty())
}

/// One line of pre-push stdin: `<local ref> <local sha> <remote ref> <remote sha>`.
fn base_from_push(root: &Path, line: &str) -> Option<String> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    let [_, local, _, remote] = parts[..] else {
        return None;
    };
    let known = |sha: &str| sha != ZERO && run(&["git", "cat-file", "-e", sha], root, 10).ok();
    match (local == ZERO, known(remote)) {
        (true, _) => None,
        (false, true) => Some(remote.to_string()),
        (false, false) => merge_base(root, local, &DEFAULT_BRANCHES),
    }
}

/// Where the commits being pushed start: the remote tip, or where they left the default branch.
pub fn push_base(root: &Path, stdin_lines: &[String]) -> String {
    let upstream = || {
        merge_base(
            root,
            "HEAD",
            &["@{upstream}", "origin/HEAD", "origin/main", "origin/master"],
        )
    };
    let parent = || {
        let has_parent = !git(&["rev-parse", "-q", "--verify", "HEAD~1"], root).is_empty();
        (if has_parent { "HEAD~1" } else { "HEAD" }).to_string()
    };
    stdin_lines
        .iter()
        .find_map(|l| base_from_push(root, l))
        .or_else(upstream)
        .unwrap_or_else(parent)
}

/// Run one km gate: its last line when it passed; the failure is recorded otherwise.
fn km_gate(res: &mut Findings, root: &Path, label: &str, args: &[String]) -> Option<String> {
    let cmd: Vec<&str> = ["km"]
        .into_iter()
        .chain(args.iter().map(String::as_str))
        .chain(["--format", "short"])
        .collect();
    let out = run(&cmd, root, 300);
    if out.ok() {
        return Some(out.last_line().to_string());
    }
    let why = if out.text.is_empty() {
        format!("exit {}", out.code)
    } else {
        out.last_line().to_string()
    };
    res.fail(format!(
        "[km {label}] {why}\n  reproduce: {}",
        cmd.join(" ")
    ));
    None
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Every kimün gate that is switched on: (label, arguments).
fn kimun_gates(g: &Gate, base: &str) -> Vec<(&'static str, Vec<String>)> {
    let (tolerance, ratio) = (g.push_tolerance.to_string(), g.max_dup_ratio.to_string());
    let (infra, tokens) = (g.infra_fail_on.join(","), g.context_max_tokens.to_string());
    let score = [
        "score",
        "--trend",
        base,
        "--fail-if-worse",
        "--gate-tolerance",
        &tolerance,
        "--fail-below",
        &g.fail_below,
    ];
    let all = [
        (true, "score", strings(&score)),
        (true, "dups", strings(&["dups", "--max-dup-ratio", &ratio])),
        (
            !g.infra_fail_on.is_empty(),
            "infra",
            strings(&["infra", "smells", "--since-ref", base, "--fail-on", &infra]),
        ),
        (
            g.dead_doc_refs,
            "docs refs",
            strings(&["docs", "refs", "--since-ref", base, "--fail-on-dead"]),
        ),
        (
            g.context_max_tokens > 0,
            "docs context",
            strings(&["docs", "context", "--max-tokens", &tokens]),
        ),
    ];
    all.into_iter()
        .filter(|(on, ..)| *on)
        .map(|(_, label, args)| (label, args))
        .collect()
}

fn kimun_full(res: &mut Findings, root: &Path, base: &str, g: &Gate) {
    for (label, args) in kimun_gates(g, base) {
        let passed = km_gate(res, root, label, &args);
        if let Some(line) = passed.filter(|_| label == "score") {
            res.note(line);
        }
    }
    let impact = run(
        &["km", "impact", "--since-ref", base, "--format", "short"],
        root,
        300,
    );
    if impact.ok() && !impact.text.is_empty() {
        res.note(impact.last_line().to_string());
    }
}

fn project_commands(res: &mut Findings, root: &Path, cfg: &Config) {
    let commands = [("lint", &cfg.checks.lint), ("test", &cfg.checks.test)];
    for (key, cmd) in commands.into_iter().filter(|(_, cmd)| !cmd.is_empty()) {
        let out = run_project(cmd, root, 1800);
        if !out.ok() {
            res.fail(format!("[{key}] `{cmd}` failed:\n{}", tail(&out.text, 25)));
        }
    }
}

/// The code-health gates (kimün) against `base`: score, duplication, infra, docs, impact.
pub fn health(root: &Path, cfg: &Config, base: &str) -> Findings {
    let mut res = Findings::default();
    if !which("km") {
        res.note("km not installed: health gate skipped".into());
    } else if has_head(root) {
        kimun_full(&mut res, root, base, &cfg.gate);
    }
    res
}

/// Full kimün against the base of the push, plus the project's own lint and tests.
pub fn pre_push(root: &Path, cfg: &Config, base: &str) -> Findings {
    let started = now();
    let mut res = Findings::default();
    if !git(&["status", "--porcelain", "--untracked-files=no"], root).is_empty() {
        res.note("working tree has uncommitted changes: km measures the working tree".into());
    }
    res.extend(health(root, cfg, base));
    project_commands(&mut res, root, cfg);
    save_status(root, "push", &res, started);
    res
}

#[cfg(test)]
#[path = "push_test.rs"]
mod tests;
