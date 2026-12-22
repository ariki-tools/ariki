//! The checks that read each touched file: secrets, linters and agent-mistake rules. At commit,
//! the tools another hook manager already runs are skipped and named.

use crate::checks::{self, Findings, Source};
use crate::config::Config;
use crate::project;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

fn secrets(root: &Path, files: &[String], source: Source) -> Findings {
    match source {
        Source::Index => checks::secrets_staged(root),
        _ => checks::secrets_files(root, files),
    }
}

/// At commit, the tools another hook manager already runs (they would run twice).
fn duplicates(root: &Path, source: Source, cfg: &Config) -> BTreeSet<&'static str> {
    let at_commit = matches!(source, Source::Index) && cfg.checks.skip_duplicates;
    if at_commit {
        project::run_at_commit(root)
    } else {
        BTreeSet::new()
    }
}

/// The checks that read each file: secrets, linters, agent-mistake rules.
pub(super) fn file_checks(root: &Path, files: &[String], source: Source, cfg: &Config) -> Findings {
    let deadline = Instant::now() + Duration::from_secs(120);
    let mut res = Findings::default();
    let skip = duplicates(root, source, cfg);
    let c = &cfg.checks;
    if c.secrets && !skip.contains("gitleaks") {
        res.extend(secrets(root, files, source));
    }
    res.extend(checks::change_tools(
        root, files, source, &skip, cfg, deadline,
    ));
    if c.agent_rules {
        res.extend(checks::agent_rules(root, files, source));
    }
    if !skip.is_empty() {
        let names: Vec<&str> = skip.into_iter().collect();
        res.note(format!(
            "already run by your other commit hooks, skipped here: {}",
            names.join(", ")
        ));
    }
    res
}
