//! Execute one planned check and capture its diagnostics.
use super::{Outcome, Step, plan::Check};
use crate::config::Config;
use crate::gates;
use crate::util::{now, run_project, tail, which};
use std::path::Path;

fn health(root: &Path, cfg: &Config, base: &str) -> Outcome {
    // Security and mandatory documentation checks must run even without km.
    let res = gates::health(root, cfg, base);
    if !res.ok() {
        Outcome::Failed(res.problems.join("\n"))
    } else if !which("km") {
        Outcome::Unavailable("km")
    } else {
        Outcome::Passed
    }
}

/// gitleaks over the commits being shipped; exit 1 means it found something.
fn secrets(root: &Path, commits: &str) -> Outcome {
    if !which("gitleaks") {
        return Outcome::Unavailable("gitleaks");
    }
    let range = format!("--log-opts={commits}");
    match crate::checks::gitleaks(root, &["git", &range], "the commit range", 300) {
        Ok(()) => Outcome::Passed,
        Err(reason) => Outcome::Failed(reason),
    }
}

fn command(root: &Path, cmd: &str) -> Outcome {
    let out = run_project(cmd, root, 3600);
    if out.ok() {
        Outcome::Passed
    } else {
        Outcome::Failed(tail(&out.text, 25))
    }
}

pub(super) fn execute(root: &Path, cfg: &Config, name: String, check: &Check) -> Step {
    let started = now();
    let outcome = match check {
        Check::Health(base) => health(root, cfg, base),
        Check::Secrets(base) => secrets(root, base),
        Check::Command(cmd) => command(root, cmd),
    };
    Step {
        name,
        outcome,
        seconds: ((now() - started) * 10.0).round() / 10.0,
    }
}
