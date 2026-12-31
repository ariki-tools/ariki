//! Stop compares pending changes with the uncommitted file hashes saved at session start.
//! A clean path drops out whether it was restored or committed. The comparison
//! cannot identify who edited a file or prove the original state was restored.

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

/// Pending files that differ from the baseline, or None if the session has no baseline.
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
