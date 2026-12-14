//! Where indexes live: `.git/ariki/index/<state>/`, one directory per state of the code they
//! read (`state`), the newest three kept (`prune`), one run at a time (`lock`).

use crate::util::{now, state_dir};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub fn base(root: &Path) -> PathBuf {
    state_dir(root).join("index")
}

/// The index file of one indexer for one project root at a state.
pub fn file(root: &Path, state: &str, tool: &str, dir: &str) -> PathBuf {
    let slug = dir.replace(['/', '.'], "_");
    base(root).join(state).join(format!("{tool}-{slug}.scip"))
}

/// Remember how a run went, for `ariki index --status`.
pub fn record(root: &Path, state: &str, results: &[Value]) {
    let entry = json!({"state": state, "at": now(), "results": results});
    let _ = std::fs::write(base(root).join("status.json"), entry.to_string());
}

pub fn status(root: &Path) -> Value {
    crate::util::read_json(&base(root).join("status.json"))
}

/// Mark a state as just used, so pruning keeps it.
pub fn touch(root: &Path, state: &str) {
    let dir = base(root).join(state);
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join("used"), now().to_string());
}

/// When a state was last used: its mark, else when its directory changed.
pub(super) fn used(dir: &Path) -> Option<std::time::SystemTime> {
    let marked = dir.join("used").metadata().ok();
    let meta = marked.or_else(|| dir.metadata().ok())?;
    meta.modified().ok()
}

pub(super) fn has_index(dir: &Path) -> bool {
    let files = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let scip = |f: &std::fs::DirEntry| f.path().extension().is_some_and(|e| e == "scip");
    files.into_iter().any(|f| scip(&f))
}

#[cfg(test)]
#[path = "store_test.rs"]
mod tests;
