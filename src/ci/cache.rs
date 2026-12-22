//! Reusable project checks by tree and base, shared by every
//! worktree of the repository (they live in the common git directory).

use super::Step;
use crate::util::{git, now, read_json};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

// Tool availability and documentation scope must be checked on every run.
pub(super) fn reusable(cfg: &crate::config::Config) -> bool {
    cfg.gate.progressive_lint.is_empty()
        && cfg.checks.required_sast.is_none()
        && !cfg.gate.stale_docs
        && !cfg.gate.progressive_duplication
}

pub(super) fn path(root: &Path, tree: &str, base: &str) -> PathBuf {
    let common = git(
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        root,
    );
    let dir = PathBuf::from(common).join("ariki/ci");
    let _ = std::fs::create_dir_all(&dir);
    let base_sha = git(&["rev-parse", base], root);
    dir.join(format!(
        "{tree}-{}.json",
        &base_sha[..base_sha.len().min(12)]
    ))
}

fn step(s: &Value) -> Step {
    Step {
        name: s["name"].as_str().unwrap_or("").into(),
        ok: true,
        seconds: s["seconds"].as_f64().unwrap_or(0.0),
        detail: String::new(),
    }
}

/// The steps of an earlier run that passed.
pub(super) fn passed(path: &Path) -> Option<Vec<Step>> {
    let data = read_json(path);
    data["ok"].as_bool().filter(|ok| *ok)?;
    Some(data["steps"].as_array()?.iter().map(step).collect())
}

pub(super) fn save(path: &Path, steps: &[Step]) {
    let ok = steps.iter().all(|s| s.ok);
    let list: Vec<Value> = steps
        .iter()
        .map(|s| json!({"name": s.name, "ok": s.ok, "seconds": s.seconds}))
        .collect();
    let data = json!({"ok": ok, "at": now(), "steps": list});
    let _ = std::fs::write(path, data.to_string());
}
