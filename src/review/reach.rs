//! The calls a change left behind, as a risk factor and as context for the reviewers.

use crate::graph;
use std::path::Path;

/// Points for the risk and the lines for the prompt, or nothing when the change left none.
pub(super) fn left_behind(root: &Path, base: &str) -> Option<(u32, String, String)> {
    let effects = graph::impact(root, base, &graph::changed_since(root, base));
    if effects.is_empty() {
        return None;
    }
    let calls: usize = effects.iter().map(|e| e.callers.len()).sum();
    let listed = graph::describe(&effects, 10).join("\n");
    let context = format!("Calls this change left as they were:\n{listed}");
    let points = (calls as u32 * 2).min(15);
    Some((points, format!("calls left behind: {calls}"), context))
}

#[cfg(test)]
#[path = "reach_test.rs"]
mod tests;
