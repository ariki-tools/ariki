//! The steps of the local CI and how each one runs: in parallel, one thread per step.

use super::execute::execute;
use super::health::health;
use super::plan::{Check, plan};
use super::{Outcome, Step};
use crate::config::Config;
use std::path::Path;

pub(super) fn run_all(
    root: &Path,
    cfg: &Config,
    base: &str,
    head: &str,
    observations: &mut crate::gates::Observations,
) -> Vec<Step> {
    let checks = plan(cfg, base, head);
    if !super::reuse::can_save(cfg) {
        // Project commands may generate files. Measure the clean revision first.
        let mut steps = health(root, cfg, base, observations);
        steps.extend(parallel(root, checks));
        return steps;
    }
    std::thread::scope(|scope| {
        let worker = scope.spawn(|| health(root, cfg, base, observations));
        let rest = parallel(root, checks);
        let mut steps = worker.join().unwrap_or_else(|err| vec![worker_failed(err)]);
        steps.extend(rest);
        steps
    })
}

fn worker_failed(_: Box<dyn std::any::Any + Send>) -> Step {
    Step {
        name: "worker".into(),
        outcome: Outcome::Failed(
            "A CI check stopped unexpectedly. Run ariki ci --fresh to retry.".into(),
        ),
        seconds: 0.0,
    }
}

fn parallel(root: &Path, checks: Vec<(String, Check)>) -> Vec<Step> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = checks
            .into_iter()
            .map(|(name, check)| scope.spawn(move || execute(root, name, &check)))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(worker_failed))
            .collect()
    })
}
