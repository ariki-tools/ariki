//! When an agent finishes: the calls its change left behind, named once per session. The
//! notice asks it to look, not to change anything, so a second stop with the same callers
//! passes.

use crate::config::Config;
use crate::graph;
use crate::util::{read_json, state_dir};
use serde_json::json;
use std::path::Path;

/// Call sites listed per function.
const SHOWN: usize = 5;

/// The notice for `session`'s changes to `files`, unless it already saw this one.
pub fn graph_notice(root: &Path, cfg: &Config, session: &str, files: &[String]) -> Option<String> {
    if !cfg.checks.graph {
        return None;
    }
    let lines = graph::describe(&graph::impact(root, "HEAD", files), SHOWN);
    if lines.is_empty() {
        return None;
    }
    let text = lines.join("\n");
    let path = state_dir(root).join("graph-notice.json");
    let seen = read_json(&path);
    if seen["session"] == session && seen["text"] == text.as_str() {
        return None;
    }
    let _ = std::fs::write(&path, json!({"session": session, "text": text}).to_string());
    Some(text)
}

#[cfg(test)]
#[path = "graph_test.rs"]
mod tests;
