//! Report scanner coverage alongside the progressive health trends.
use super::{Outcome, Step};
use crate::checks::Findings;
use crate::util::{now, which};
use crate::{config::Config, gates};
use std::path::Path;

pub(super) fn health(
    root: &Path,
    cfg: &Config,
    base: &str,
    observations: &mut gates::Observations,
) -> Vec<Step> {
    // Security and mandatory documentation checks must run even without km.
    let started = now();
    let mut res = gates::observed_health(root, cfg, base, observations);
    if !which("km") {
        res.unavailable.insert("km");
    }
    results(res, ((now() - started) * 10.0).round() / 10.0)
}

fn results(mut res: Findings, seconds: f64) -> Vec<Step> {
    let mut steps = vec![Step {
        name: "health".into(),
        outcome: verdict(&mut res),
        seconds,
    }];
    // The health row already includes the time spent on all scanners.
    steps.extend(res.unavailable.into_iter().map(|tool| Step {
        name: format!("health.{tool}"),
        outcome: Outcome::Unavailable(tool),
        seconds: 0.0,
    }));
    steps
}

// Keep the original health verdict and first tool for schema 1 readers.
fn verdict(res: &mut Findings) -> Outcome {
    let mut notes: Vec<_> = res
        .notes
        .iter()
        .filter(|line| trend(line))
        .cloned()
        .collect();
    if !res.ok() {
        notes.append(&mut res.problems);
        Outcome::Failed(notes.join("\n"))
    } else if res.unavailable.remove("km") {
        Outcome::Unavailable("km")
    } else if let Some(tool) = res.unavailable.pop_first() {
        Outcome::Unavailable(tool)
    } else {
        summary(notes)
    }
}

fn trend(line: &str) -> bool {
    line.starts_with("[km dups] base ") || line.starts_with("[km score] base ")
}

fn summary(notes: Vec<String>) -> Outcome {
    if notes.is_empty() {
        Outcome::Passed
    } else {
        Outcome::Summary(notes.join("\n"))
    }
}

#[cfg(test)]
#[path = "health_test.rs"]
mod tests;
