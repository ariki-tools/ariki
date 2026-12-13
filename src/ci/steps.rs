//! The steps of the local CI and how each one runs: in parallel, one thread per step.

use super::Step;
use super::plan::{Check, plan};
use crate::config::Config;
use crate::gates;
use crate::util::{now, run, run_project, tail};
use std::path::Path;

fn health(root: &Path, cfg: &Config, base: &str) -> (bool, String) {
    let res = gates::health(root, cfg, base);
    (res.ok(), res.problems.join("\n"))
}

/// gitleaks over the commits being shipped; exit 1 means it found something.
fn secrets(root: &Path, base: &str) -> (bool, String) {
    let range = format!("--log-opts={base}..HEAD");
    let argv = ["gitleaks", "git", &range, "--no-banner", "--redact"];
    let out = run(&argv, root, 300);
    (out.code != 1, out.text)
}

fn command(root: &Path, cmd: &str) -> (bool, String) {
    let out = run_project(cmd, root, 3600);
    (out.ok(), tail(&out.text, 25))
}

fn execute(root: &Path, cfg: &Config, name: String, check: &Check) -> Step {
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
        detail: if ok { String::new() } else { detail },
    }
}

pub(super) fn run_all(root: &Path, cfg: &Config, base: &str) -> Vec<Step> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = plan(cfg, base)
            .into_iter()
            .map(|(name, check)| scope.spawn(move || execute(root, cfg, name, &check)))
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()).collect()
    })
}
