//! The gates: what must hold before an agent stops, before a commit, before a push.

mod commit;
mod push;

pub use commit::commit_msg;
pub use push::{health, pre_push, push_base};

use crate::checks::{self, Findings, Source};
use crate::config::Config;
use crate::project;
use crate::util::{changed_files, git, now, read_json, staged_files, state_dir};
use serde_json::json;
use std::collections::BTreeSet;
use std::path::Path;

/// Remember the last result of each gate; the status line reads it.
pub(crate) fn save_status(root: &Path, name: &str, res: &Findings, started: f64) {
    let path = state_dir(root).join("status.json");
    let mut data = read_json(&path);
    let seconds = ((now() - started) * 100.0).round() / 100.0;
    data[name] =
        json!({"ok": res.ok(), "problems": res.problems.len(), "at": now(), "seconds": seconds});
    let _ = std::fs::write(path, data.to_string());
}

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

fn change_checks(root: &Path, files: &[String], source: Source, cfg: &Config) -> Findings {
    let mut res = Findings::default();
    let skip = duplicates(root, source, cfg);
    if cfg.checks.secrets && !skip.contains("gitleaks") {
        res.extend(secrets(root, files, source));
    }
    if cfg.checks.linters {
        res.extend(checks::lint(root, files, &skip));
    }
    if !skip.is_empty() {
        let names: Vec<&str> = skip.into_iter().collect();
        res.note(format!(
            "already run by your other commit hooks, skipped here: {}",
            names.join(", ")
        ));
    }
    res.extend(checks::snapshot_gate(root, files, source, cfg));
    res
}

/// What the agent changed and has not committed: run when it says it is done.
pub fn working_changes(root: &Path, cfg: &Config) -> Findings {
    session_changes(root, cfg, &changed_files(root))
}

/// The uncommitted changes in `files` only: what one session did.
pub fn session_changes(root: &Path, cfg: &Config, files: &[String]) -> Findings {
    let started = now();
    let files = files.to_vec();
    if files.is_empty() {
        return Findings::default();
    }
    let res = change_checks(root, &files, Source::Worktree, cfg);
    save_status(root, "change", &res, started);
    res
}

/// A commit straight onto a protected branch, when the project works in worktrees.
pub fn on_protected_branch(root: &Path, cfg: &Config) -> Option<String> {
    let branch = git(&["symbolic-ref", "--short", "-q", "HEAD"], root);
    let protected = cfg.guard.protected_branches.contains(&branch);
    let first_commit = !crate::util::has_head(root);
    (cfg.worktree.protect_base && protected && !first_commit).then(|| {
        format!(
            "commits to {branch} are not allowed: start a worktree with `ariki wt new <name>` and commit there"
        )
    })
}

/// Only the stage: exactly what this commit will contain.
pub fn pre_commit(root: &Path, cfg: &Config) -> Findings {
    let started = now();
    let mut res = Findings::default();
    if let Some(problem) = on_protected_branch(root, cfg) {
        res.fail(problem);
        save_status(root, "stage", &res, started);
        return res;
    }
    let files = staged_files(root);
    if files.is_empty() {
        return res;
    }
    res.extend(change_checks(root, &files, Source::Index, cfg));
    let unstaged = git(&["diff", "--name-only"], root);
    let partial: Vec<&str> = unstaged
        .lines()
        .filter(|f| files.iter().any(|s| s == f))
        .collect();
    if !partial.is_empty() {
        res.note(format!(
            "partly staged (linters read the working copy): {}",
            partial.join(", ")
        ));
    }
    save_status(root, "stage", &res, started);
    res
}

/// A report for people: the verdict, then problems and notes, at most `max_lines`.
pub fn render(name: &str, res: &Findings, max_lines: usize) -> String {
    let verdict = if res.ok() { "ok" } else { "FAILED" };
    let problems = res.problems.iter().map(|p| format!("  ✗ {p}"));
    let notes = res.notes.iter().map(|n| format!("  · {n}"));
    let text: Vec<String> = std::iter::once(format!("ariki {name}: {verdict}"))
        .chain(problems)
        .chain(notes)
        .collect();
    let lines: Vec<&str> = text.iter().flat_map(|t| t.lines()).collect();
    let mut out = lines
        .iter()
        .take(max_lines)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if lines.len() > max_lines {
        out.push_str(&format!("\n  … {} more lines", lines.len() - max_lines));
    }
    out
}

#[cfg(test)]
#[path = "render_test.rs"]
mod tests;
