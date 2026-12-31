//! Tier 2: full kimün against the base of the push, plus the project's own lint and tests.

use super::health::health;
use super::merge::past_default;
use super::save_status;
use crate::checks::Findings;
use crate::config::{Config, Gate};
use crate::util::{git, now, run, run_project, tail};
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
        (false, true) => Some(past_default(root, local, remote.to_string())),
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
        .map(|base| past_default(root, "HEAD", base))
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

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// Every kimün gate that is switched on: (label, arguments).
pub(super) fn kimun_gates(
    g: &Gate,
    base: &str,
    score_base: &str,
) -> Vec<(&'static str, Vec<String>)> {
    // Anything but "project" is "changed", for the flag and the tolerance alike.
    let (scope, tolerance) = match g.push_scope.as_str() {
        "project" => ("project", g.push_tolerance),
        _ => ("changed", g.commit_tolerance),
    };
    let (tolerance, ratio) = (tolerance.to_string(), g.max_dup_ratio.to_string());
    let (infra, tokens) = (g.infra_fail_on.join(","), g.context_max_tokens.to_string());
    let mut score = vec![
        "score",
        "--trend",
        score_base,
        "--fail-if-worse",
        "--gate-scope",
        scope,
        "--gate-tolerance",
        &tolerance,
    ];
    if !g.progressive_score {
        score.extend(["--fail-below", &g.fail_below]);
    }
    let all = [
        (true, "score", strings(&score)),
        (
            !g.progressive_duplication,
            "dups",
            strings(&["dups", "--max-dup-ratio", &ratio]),
        ),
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

fn project_commands(res: &mut Findings, root: &Path, cfg: &Config) {
    let commands = [("lint", &cfg.checks.lint), ("test", &cfg.checks.test)];
    for (key, cmd) in commands
        .into_iter()
        .filter(|(_, cmd)| !cmd.trim().is_empty())
    {
        let out = run_project(cmd, root, 1800);
        if !out.ok() {
            res.fail(format!("[{key}] `{cmd}` failed:\n{}", tail(&out.text, 25)));
        }
    }
    if let Some(why) = crate::project::missing_tests(root, &cfg.checks.test) {
        res.note(format!("no tests ran: {why}"));
    }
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
