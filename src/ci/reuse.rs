//! When a previous CI result can replace project checks on the same tree.

use super::Step;
use super::execute::execute;
use super::plan::{Check, plan};
use crate::config::Config;
use crate::util::which;
use std::path::Path;

// Required scans and documentation scope must be checked on every run.
pub(super) fn can_save(cfg: &Config) -> bool {
    // Older versions could save a pass for an explicit blank step.
    cfg.ci.steps.iter().all(|cmd| !cmd.trim().is_empty())
        && cfg.gate.progressive_lint.is_empty()
        && cfg.checks.required_sast.is_none()
        && !cfg.gate.stale_docs
        && !cfg.gate.progressive_duplication
        && !cfg.gate.progressive_health()
}

pub(super) fn can_read(cfg: &Config, fresh: bool) -> bool {
    can_save(cfg) && !fresh && which("km")
}

// Require the complete plan in order, including repeated project commands.
pub(super) fn load(
    root: &Path,
    cfg: &Config,
    base: &str,
    head: &str,
    path: &Path,
) -> Option<Vec<Step>> {
    let mut steps = super::cache::passed(path)?;
    let checks = plan(cfg, base, head);
    let after_health = &mut steps[1..];
    let cached = after_health.iter().map(|s| &s.name);
    if !cached.eq(checks.iter().map(|(name, _)| name)) {
        return None;
    }
    // Only the built-in scan depends on the commit range. A project command
    // can also be called "secrets".
    for (step, (name, check)) in after_health.iter_mut().zip(checks) {
        if matches!(check, Check::Secrets(_)) {
            *step = execute(root, name, &check);
        }
    }
    Some(steps)
}
