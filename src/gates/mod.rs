//! The gates: what must hold before an agent stops, before a commit, before a push.

mod commit;
mod docs;
mod duplication;
mod edit;
mod files;
mod graph;
mod health;
mod index_docs;
mod merge;
mod progressive;
mod push;
mod render;
pub use render::render;

pub use commit::commit_msg;
pub use edit::edit_checks;
pub use graph::graph_notice;
pub use health::health;
pub(crate) use health::observed_health;
mod observations;
pub use observations::Observations;
pub use push::{pre_push, push_base};

use crate::checks::{self, Findings, Source};
use crate::config::Config;
use crate::util::{changed_files, git, now, read_json, staged_files, state_dir};
use serde_json::json;
use std::path::Path;

/// An incomplete check supersedes any previous verdict for this gate.
pub(crate) fn clear_status(root: &Path, name: &str) {
    let path = state_dir(root).join("status.json");
    let mut data = read_json(&path);
    if let Some(gates) = data.as_object_mut() {
        gates.remove(name);
        let _ = std::fs::write(path, data.to_string());
    }
}

/// Remember the last result of each gate; the status line reads it.
pub(crate) fn save_status(root: &Path, name: &str, res: &Findings, started: f64) {
    let path = state_dir(root).join("status.json");
    let mut data = read_json(&path);
    let seconds = ((now() - started) * 100.0).round() / 100.0;
    data[name] =
        json!({"ok": res.ok(), "problems": res.problems.len(), "at": now(), "seconds": seconds});
    let _ = std::fs::write(path, data.to_string());
}

fn change_checks(root: &Path, files: &[String], source: Source, cfg: &Config) -> Findings {
    let mut res = files::file_checks(root, files, source, cfg);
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
    if files.is_empty() {
        return Findings::default();
    }
    let mut res = change_checks(root, files, Source::Worktree, cfg);
    if cfg.gate.stale_docs && crate::util::has_head(root) {
        docs::session(&mut res, root, files);
    }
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
    let own = merge::own_paths(root);
    if crate::util::has_head(root) {
        docs::staged(&mut res, root, cfg.gate.stale_docs, own.as_ref());
    }
    let mut files = staged_files(root);
    // The secrets scan reads the whole stage, even when no file is left to check.
    let staged = !files.is_empty();
    if let Some(own) = &own {
        files.retain(|file| own.contains(file));
        res.note("merging: files taken unchanged from either side are not judged".into());
    }
    if staged {
        res.extend(change_checks(root, &files, Source::Index, cfg));
        note_partial(&mut res, root, &files);
    }
    save_status(root, "stage", &res, started);
    res
}

fn note_partial(res: &mut Findings, root: &Path, files: &[String]) {
    let unstaged = git(&["diff", "--name-only", "-z"], root);
    let partial: Vec<&str> = unstaged
        .split_terminator('\0')
        .filter(|f| files.iter().any(|s| s == f))
        .collect();
    if !partial.is_empty() {
        res.note(format!(
            "partly staged (progressive lint reads the index, other tools may read the working copy): {}",
            partial.join(", ")
        ));
    }
}
