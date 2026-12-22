//! The edit tier, right after an agent writes files: they are formatted first (no agent
//! involved), then checked for what layout cannot fix.

use crate::checks::{self, Findings, Source};
use crate::config::Config;
use std::path::Path;
use std::time::{Duration, Instant};

/// Format, then lint what layout cannot fix, the agent-mistake rules and function complexity.
pub fn edit_checks(root: &Path, files: &[String], cfg: &Config) -> Findings {
    let deadline = Instant::now() + Duration::from_secs(40);
    let mut res = Findings::default();
    let formatted = checks::format(root, files, cfg.hooks.format);
    res.extend(checks::change_tools(
        root,
        files,
        Source::Worktree,
        &formatted,
        cfg,
        deadline,
    ));
    if cfg.checks.agent_rules {
        res.extend(checks::agent_rules(root, files, Source::Worktree));
    }
    for f in files {
        res.extend(checks::km_functions(root, f, cfg));
    }
    res
}
