//! The steps of the local CI and how each one runs: in parallel, one thread per step.

use super::Step;
use super::execute::execute;
use super::plan::{Check, plan};
use crate::config::Config;
use std::path::Path;

pub(super) fn run_all(root: &Path, cfg: &Config, base: &str, head: &str) -> Vec<Step> {
    let mut checks = plan(cfg, base, head);
    let health = Check::Health(base.into());
    if cfg.checks.required_sast.is_none() && !cfg.gate.progressive_duplication {
        checks.insert(0, ("health".into(), health));
        return parallel(root, cfg, checks);
    }
    // Project commands may generate files. Measure the clean revision first.
    let mut steps = vec![execute(root, cfg, "health".into(), &health)];
    steps.extend(parallel(root, cfg, checks));
    steps
}

fn worker_failed(_: Box<dyn std::any::Any + Send>) -> Step {
    Step {
        name: "worker".into(),
        ok: false,
        seconds: 0.0,
        detail: "A CI check stopped unexpectedly. Run ariki ci --fresh to retry.".into(),
    }
}

fn parallel(root: &Path, cfg: &Config, checks: Vec<(String, Check)>) -> Vec<Step> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = checks
            .into_iter()
            .map(|(name, check)| scope.spawn(move || execute(root, cfg, name, &check)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(worker_failed))
            .collect()
    })
}

// A tree hash cannot attest to the history being pushed or the current scanner.
pub(super) fn refresh_secrets(
    root: &Path,
    cfg: &Config,
    base: &str,
    head: &str,
    steps: &mut Vec<Step>,
) {
    steps.retain(|s| s.name != "secrets");
    if let Some((name, check)) = super::plan::secrets(cfg, base, head) {
        steps.push(execute(root, cfg, name, &check));
    }
}
