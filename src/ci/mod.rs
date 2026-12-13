//! `ariki ci`: the CI, run locally. Every check of the push tier, the secrets of the
//! commits being shipped, the project's lint and tests and any extra steps, in parallel,
//! on HEAD. A tree that passed once is never checked again. `--signoff` tells GitHub.

mod cache;
mod plan;
mod report;
mod signoff;
mod steps;

pub use report::render;
pub use signoff::signoff;

use crate::checks::Findings;
use crate::config::Config;
use crate::gates;
use crate::util::{git, now};
use std::path::Path;

/// One check and how it went.
#[derive(Debug, Clone)]
pub struct Step {
    pub name: String,
    pub ok: bool,
    pub seconds: f64,
    pub detail: String,
}

pub struct Report {
    pub head: String,
    pub cached: bool,
    pub steps: Vec<Step>,
}

impl Report {
    pub fn ok(&self) -> bool {
        self.steps.iter().all(|s| s.ok)
    }
}

fn remember(root: &Path, steps: &[Step], started: f64) {
    let mut summary = Findings::default();
    for step in steps.iter().filter(|s| !s.ok) {
        summary.fail(step.name.clone());
    }
    gates::save_status(root, "ci", &summary, started);
}

const DIRTY: &str =
    "uncommitted changes: commit them first (ariki ci checks HEAD, and what it signs off is HEAD)";

/// Run the local CI on HEAD. Uncommitted changes are refused: they would not be in it.
pub fn run_ci(root: &Path, cfg: &Config, base: &str, fresh: bool) -> Result<Report, String> {
    if !git(&["status", "--porcelain"], root).is_empty() {
        return Err(DIRTY.into());
    }
    let head = git(&["rev-parse", "HEAD"], root);
    let tree = git(&["rev-parse", "HEAD^{tree}"], root);
    let path = cache::path(root, &tree, base);
    if let Some(steps) = cache::passed(&path).filter(|_| !fresh) {
        return Ok(Report {
            head,
            cached: true,
            steps,
        });
    }
    let started = now();
    let steps = steps::run_all(root, cfg, base);
    cache::save(&path, &steps);
    remember(root, &steps, started);
    Ok(Report {
        head,
        cached: false,
        steps,
    })
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
