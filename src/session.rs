//! What a session changed, so the stop gate judges only that: a baseline of the working tree
//! taken when the session starts (every uncommitted file and its content hash). At stop, a
//! file is the session's when it is new since then or its content differs. Edits made through
//! the shell count as much as the agent's edit tool; another session's work does not.

use crate::util::{changed_files, git, read_json, state_dir};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

fn path(root: &Path, session: &str) -> Option<PathBuf> {
    let safe: String = session
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    if safe.is_empty() {
        return None;
    }
    let dir = state_dir(root).join("sessions");
    let _ = std::fs::create_dir_all(&dir);
    Some(dir.join(format!("{safe}.json")))
}

/// Content hash of each file as it is now; "-" for a file that no longer exists.
fn hashes(root: &Path, files: &[String]) -> Map<String, Value> {
    let present: Vec<&str> = files
        .iter()
        .filter(|f| root.join(f).is_file())
        .map(String::as_str)
        .collect();
    let mut argv = vec!["hash-object", "--"];
    argv.extend(&present);
    let out = if present.is_empty() {
        String::new()
    } else {
        git(&argv, root)
    };
    let mut map: Map<String, Value> = present
        .iter()
        .zip(out.lines())
        .map(|(f, h)| (f.to_string(), Value::from(h)))
        .collect();
    for f in files {
        map.entry(f.clone()).or_insert_with(|| Value::from("-"));
    }
    map
}

/// Remember the uncommitted state when a session starts (kept if it already exists).
pub fn record_baseline(root: &Path, session: &str) {
    ensure_baseline(root, session);
}

pub(crate) fn ensure_baseline(root: &Path, session: &str) -> bool {
    let Some(file) = path(root, session) else {
        return false;
    };
    if file.exists() {
        return file.is_file();
    }
    let state = hashes(root, &changed_files(root));
    std::fs::write(file, Value::Object(state).to_string()).is_ok()
}

/// Files this session changed, or None when it has no baseline (hooks installed mid-session).
pub fn changed_since_start(root: &Path, session: &str) -> Option<Vec<String>> {
    let file = path(root, session)?;
    if !file.exists() {
        return None;
    }
    let before = read_json(&file);
    let now = hashes(root, &changed_files(root));
    let changed = now.into_iter().filter(|(f, h)| before.get(f) != Some(h));
    Some(changed.map(|(f, _)| f).collect())
}

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
