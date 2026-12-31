//! Local CI and explicit policy checks.

use super::{load, root};
use ariki::{ci, policy, worktree};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub(crate) struct CiArgs {
    /// Require checks from an absolute policy path outside the repository
    #[arg(long, requires = "base")]
    policy: Option<PathBuf>,
    #[arg(long, requires = "policy")]
    policy_sha256: Option<String>,
    /// Git ref to compare against (default: the base branch)
    #[arg(long)]
    base: Option<String>,
    /// When it passes, set the `ariki/ci` commit status on GitHub (needs gh, a pushed HEAD)
    #[arg(long)]
    signoff: bool,
    /// Run even if this tree already passed
    #[arg(long)]
    fresh: bool,

    /// Exit with failure when a CI step is unavailable
    #[arg(long)]
    strict: bool,
    /// Emit a versioned report without project command strings or logs
    #[arg(long)]
    json: bool,
    /// Include fresh Git base, Kimün and progressive RuboCop check timings in JSON
    #[arg(long, requires = "json")]
    health_details: bool,
}

mod json;
mod output;

impl CiArgs {
    fn required(&self, root: &Path) -> Result<Option<policy::Report>, String> {
        let reference = self.base.as_deref();
        self.policy
            .as_deref()
            .map(|path| policy::evaluate(root, path, self.policy_sha256.as_deref(), reference))
            .transpose()
    }
}

pub(crate) fn cmd_ci(mut args: CiArgs) -> Result<u8, String> {
    let root = root()?;
    let policy = args.required(&root)?;
    if !output::policy(policy.as_ref(), args.json) {
        return Ok(1);
    }
    let cfg = load(&root)?;
    let report = if let Some(checked) = &policy {
        let base = checked
            .base
            .as_deref()
            .ok_or("policy did not resolve the CI base")?;
        let head = checked
            .head
            .as_deref()
            .ok_or("policy did not resolve HEAD")?;
        ci::run_observed(&root, &cfg, base, true, Some(head))?
    } else {
        let base = args.base.take().unwrap_or_else(|| {
            let branch = worktree::base_branch(&root, &cfg);
            worktree::base_ref(&root, &branch)
        });
        ci::run_observed(
            &root,
            &cfg,
            &base,
            args.fresh || args.strict || args.signoff,
            None,
        )?
    };
    output::finish(&root, &cfg, report, policy, args)
}
