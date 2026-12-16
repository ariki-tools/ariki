//! `ariki ci`: the CI, run locally. Every check of the push tier, the secrets of the
//! commits being shipped, the project's lint and tests and any extra steps, in parallel,
//! on HEAD. Required scans always run fresh. `--signoff` tells GitHub.

mod cache;
mod execute;
mod plan;
mod report;
mod signoff;
mod steps;

pub use report::render;
pub use signoff::signoff;

use crate::checks::Findings;
use crate::config::Config;
use crate::gates;
use crate::util::{git, now, run};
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

fn resolve_commit(root: &Path, reference: &str) -> Result<String, String> {
    let sha = git(
        &[
            "rev-parse",
            "--verify",
            "--end-of-options",
            &format!("{reference}^{{commit}}"),
        ],
        root,
    );
    if matches!(sha.len(), 40 | 64) && sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(sha)
    } else {
        Err("Cannot resolve the CI range. Commit your work and use ariki ci --base <existing-branch>.".into())
    }
}

/// Run the local CI on HEAD. Uncommitted changes are refused: they would not be in it.
pub fn run_ci(root: &Path, cfg: &Config, base: &str, fresh: bool) -> Result<Report, String> {
    let (resolved, head) = snapshot(root, base)?;
    let base = resolved.as_str();
    let tree = git(&["rev-parse", &format!("{head}^{{tree}}")], root);
    if tree.is_empty() {
        return Err("Cannot read the commit tree.".into());
    }
    let started = now();
    let path = cache::path(root, &tree, base);
    // A cached tree says nothing about the scanner available on this machine.
    let reusable = cfg.checks.required_sast.is_none();
    if reusable
        && !fresh
        && let Some(mut steps) = cache::passed(&path)
    {
        steps::refresh_secrets(root, cfg, base, &head, &mut steps);
        remember(root, &steps, started);
        return Ok(Report {
            head,
            cached: true,
            steps,
        });
    }
    let steps = steps::run_all(root, cfg, base, &head);
    if reusable {
        cache::save(&path, &steps);
    }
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

pub(crate) fn snapshot(root: &Path, base: &str) -> Result<(String, String), String> {
    let status = run(&["git", "status", "--porcelain"], root, 60);
    if !status.ok() || !status.text.is_empty() {
        return Err(DIRTY.into());
    }
    Ok((resolve_commit(root, base)?, resolve_commit(root, "HEAD")?))
}
