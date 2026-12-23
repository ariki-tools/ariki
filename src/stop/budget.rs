//! Bound repeated feedback for a single session.
use crate::util::{read_json, state_dir};
use serde_json::json;
use std::path::Path;

const STOP_BUDGET: u64 = 3;

/// Count blocked stops in a row per session; past the budget the agent is let go.
pub(super) fn within_stop_budget(root: &Path, session: &str) -> bool {
    attempt(root, session, "stop-attempts.json")
}

// Review warnings must not consume retries for actual code defects.
pub(super) fn review_attempt(root: &Path, session: &str) -> bool {
    attempt(root, session, "hook-review-attempts.json")
}

fn attempt(root: &Path, session: &str, name: &str) -> bool {
    let path = state_dir(root).join(name);
    let mut data = read_json(&path);
    let n = data[session].as_u64().unwrap_or(0) + 1;
    data[session] = json!(n);
    let _ = std::fs::write(path, data.to_string());
    n <= STOP_BUDGET
}

pub(super) fn reset_stop_budget(root: &Path, session: &str) {
    reset(root, session, "stop-attempts.json");
}

pub(super) fn reset_review(root: &Path, session: &str) {
    reset(root, session, "hook-review-attempts.json");
}

fn reset(root: &Path, session: &str, name: &str) {
    let path = state_dir(root).join(name);
    let mut data = read_json(&path);
    if let Some(map) = data.as_object_mut() {
        if map.remove(session).is_none() {
            return;
        }
        let _ = std::fs::write(path, data.to_string());
    }
}
