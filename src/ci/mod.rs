//! `ariki ci`: the CI, run locally. Every check of the push tier, the secrets of the
//! commits being shipped, the project's lint and tests and any extra steps, in parallel,
//! on HEAD. Required scans always run fresh. `--signoff` tells GitHub.

mod cache;
mod execute;
mod fingerprint;
pub mod handoff;
mod health;
mod plan;
mod range;
pub(crate) use range::{resolve_commit, snapshot};
mod report;
mod reuse;
mod signoff;
mod steps;

pub use report::{json_report, render};
pub use signoff::signoff;

use crate::checks::Findings;
use crate::config::Config;
use crate::gates;
use crate::util::{git, now};
use std::path::Path;

mod outcome;
pub use outcome::{Outcome, Report, Step};

fn remember(root: &Path, steps: &[Step], started: f64) {
    let mut summary = Findings::default();
    for step in steps.iter().filter(|s| s.failed()) {
        summary.fail(step.name.clone());
    }
    let incomplete = steps
        .iter()
        .any(|s| matches!(s.outcome, Outcome::Unavailable(_)));
    if summary.ok() && incomplete {
        gates::clear_status(root, "ci");
    } else {
        gates::save_status(root, "ci", &summary, started);
    }
}

/// Run the local CI on HEAD. Uncommitted changes are refused: they would not be in it.
pub fn run_ci(root: &Path, cfg: &Config, base: &str, fresh: bool) -> Result<Report, String> {
    run(root, cfg, snapshot(root, base)?, fresh)
}

/// Run fresh checks only on the commit that passed the external policy.
pub fn run_ci_at(root: &Path, cfg: &Config, base: &str, expected: &str) -> Result<Report, String> {
    let range = snapshot(root, base)?;
    range::check_head(root, expected, &range.1)?;
    run(root, cfg, range, true)
}

fn run(
    root: &Path,
    cfg: &Config,
    (base, head): (String, String),
    fresh: bool,
) -> Result<Report, String> {
    let tree = range::tree(root, &head)?;
    let started = now();
    let inputs = fingerprint::fingerprint(root, cfg);
    let path = cache::path(root, &tree, &base, inputs);
    let hit = reuse::can_read(cfg, fresh)
        .then(|| reuse::load(root, cfg, &base, &head, &path))
        .flatten();
    let cached = hit.is_some();
    let steps = hit.unwrap_or_else(|| steps::run_all(root, cfg, &base, &head));
    // Even a cache hit can run the scanner against a changing checkout.
    range::check_head(root, &head, &git(&["rev-parse", "HEAD"], root))?;
    // Preserve the failing check's diagnosis, including a scanner that dirtied the tree.
    // A failed report can never be signed or reused as a pass.
    if !steps.iter().any(Step::failed) {
        range::require_clean(root)
            .and_then(|()| fingerprint::verify(root, cfg, inputs))
            .inspect_err(|_| gates::clear_status(root, "ci"))?;
    }
    if reuse::can_save(cfg) && !cached {
        cache::save(&path, &steps);
    }
    remember(root, &steps, started);
    Ok(Report {
        base,
        head,
        cached,
        steps,
    })
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
