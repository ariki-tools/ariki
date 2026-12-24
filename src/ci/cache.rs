//! Reusable project checks by tree, base, policy and tools, shared by every
//! worktree of the repository (they live in the common git directory).

use super::{Outcome, Step};
use crate::util::{git, now, read_json};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

// Earlier cache entries can contain a health pass without km.
const VERSION: u8 = 2;

pub(super) fn path(root: &Path, tree: &str, base: &str, inputs: u64) -> PathBuf {
    let common = git(
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        root,
    );
    let dir = PathBuf::from(common).join("ariki/ci");
    let _ = std::fs::create_dir_all(&dir);
    let base_sha = git(&["rev-parse", base], root);
    dir.join(format!("{tree}-{base_sha:.12}-{inputs:016x}.json"))
}

fn step(s: &Value) -> Option<Step> {
    s["ok"].as_bool().filter(|ok| *ok)?;
    Some(Step {
        name: s["name"].as_str()?.into(),
        outcome: Outcome::Passed,
        seconds: s["seconds"].as_f64()?,
    })
}

/// The steps of an earlier run that passed.
pub(super) fn passed(path: &Path) -> Option<Vec<Step>> {
    let data = read_json(path);
    if data["version"] != VERSION || data["ok"] != true {
        return None;
    }
    let steps = data["steps"].as_array()?;
    if steps.first()?["name"] != "health" {
        return None;
    }
    steps.iter().map(step).collect()
}

pub(super) fn save(path: &Path, steps: &[Step]) {
    // Preserve an existing complete pass through a temporary PATH change.
    // A real failure still invalidates it, even when another tool was missing.
    let ok = steps.iter().all(Step::passed);
    if !ok && !steps.iter().any(Step::failed) {
        return;
    }
    let list: Vec<Value> = steps
        .iter()
        .map(|s| json!({"name": s.name, "ok": s.passed(), "seconds": s.seconds}))
        .collect();
    let data = json!({"version": VERSION, "ok": ok, "at": now(), "steps": list});
    let _ = std::fs::write(path, data.to_string());
}
