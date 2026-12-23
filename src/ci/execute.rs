//! Execute one planned check and capture its diagnostics.
use super::{Step, plan::Check};
use crate::config::Config;
use crate::gates;
use crate::util::{now, run_project, tail};
use std::path::Path;

fn health(root: &Path, cfg: &Config, base: &str) -> (bool, String) {
    let res = gates::health(root, cfg, base);
    let summary = res
        .notes
        .iter()
        .filter(|n| n.starts_with("[km dups] base "));
    let detail = summary
        .chain(&res.problems)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    (res.ok(), detail)
}

/// gitleaks over the commits being shipped; exit 1 means it found something.
fn secrets(root: &Path, commits: &str) -> (bool, String) {
    let range = format!("--log-opts={commits}");
    match crate::checks::gitleaks(root, &["git", &range], "the commit range", 300) {
        Ok(()) => (true, String::new()),
        Err(reason) => (false, reason),
    }
}

fn command(root: &Path, cmd: &str) -> (bool, String) {
    let out = run_project(cmd, root, 3600);
    (out.ok(), tail(&out.text, 25))
}

pub(super) fn execute(root: &Path, cfg: &Config, name: String, check: &Check) -> Step {
    let started = now();
    let (ok, detail) = match check {
        Check::Health(base) => health(root, cfg, base),
        Check::Secrets(base) => secrets(root, base),
        Check::Command(cmd) => command(root, cmd),
    };
    Step {
        name,
        ok,
        seconds: ((now() - started) * 10.0).round() / 10.0,
        detail: if ok && !matches!(check, Check::Health(_)) {
            String::new()
        } else {
            detail
        },
    }
}
