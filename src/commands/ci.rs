//! Local CI and explicit policy checks.

use super::{load, root};
use ariki::util::git;
use ariki::{ci, policy, worktree};
use std::path::{Path, PathBuf};

use super::policy_cmd::print_policy;

pub(crate) fn cmd_ci(
    mut base: Option<String>,
    signoff: bool,
    fresh: bool,
    file: Option<PathBuf>,
    pin: Option<String>,
) -> Result<u8, String> {
    let root = root()?;
    let mut expected = None;
    if let Some(path) = file {
        let reference = base.as_deref().ok_or("policy requires --base")?;
        let required = policy::evaluate(&root, &path, pin.as_deref(), Some(reference))?;
        print_policy(&required);
        if !required.ok() {
            return Ok(1);
        }
        base = required.base;
        expected = required.head;
    }
    run_project_ci(&root, base, expected, signoff, fresh)
}

fn run_project_ci(
    root: &Path,
    base: Option<String>,
    expected: Option<String>,
    signoff: bool,
    fresh: bool,
) -> Result<u8, String> {
    let cfg = load(root)?;
    let base = base.unwrap_or_else(|| {
        let branch = worktree::base_branch(root, &cfg);
        worktree::base_ref(root, &branch)
    });
    let report = ci::run_ci(root, &cfg, &base, fresh || expected.is_some())?;
    if expected.is_some_and(|head| head != report.head || git(&["rev-parse", "HEAD"], root) != head)
    {
        return Err("HEAD changed during CI".into());
    }
    finish(root, &cfg.ci.status_context, report, signoff)
}

fn finish(root: &Path, context: &str, report: ci::Report, signoff: bool) -> Result<u8, String> {
    println!("{}", ci::render(&report));
    if !report.ok() {
        return Ok(1);
    }
    if signoff {
        let steps: Vec<&str> = report.steps.iter().map(|s| s.name.as_str()).collect();
        let description = format!("ariki ci: {}", steps.join(", "));
        println!(
            "{}",
            ci::signoff(root, context, &report.head, &description)?
        );
    }
    Ok(0)
}
