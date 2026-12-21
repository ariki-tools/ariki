//! Bound repeated feedback for a single session.
use crate::util::{read_json, state_dir};
use serde_json::json;
use std::path::Path;

const STOP_BUDGET: u64 = 3;

/// Count blocked stops in a row per session; past the budget the agent is let go.
pub(super) fn within_stop_budget(root: &Path, session: &str) -> bool {
    let path = state_dir(root).join("stop-attempts.json");
    let mut data = read_json(&path);
    let n = data[session].as_u64().unwrap_or(0) + 1;
    data[session] = json!(n);
    let _ = std::fs::write(path, data.to_string());
    n <= STOP_BUDGET
}

pub(super) fn reset_stop_budget(root: &Path, session: &str) {
    let path = state_dir(root).join("stop-attempts.json");
    let mut data = read_json(&path);
    if let Some(map) = data.as_object_mut() {
        map.remove(session);
        let _ = std::fs::write(path, data.to_string());
    }
}
