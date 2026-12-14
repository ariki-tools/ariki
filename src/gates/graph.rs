//! When an agent finishes: the calls its change left behind, named once per session. The
//! notice asks it to look, not to change anything, so a second stop with the same calls
//! passes. Nothing is recomputed while the session's files stay as they were.

use crate::config::Config;
use crate::graph::{self, Effect};
use crate::util::{git, read_json, state_dir};
use serde_json::{Value, json};
use std::path::Path;

/// Call sites listed per function.
const SHOWN: usize = 5;

/// The content of the session's files: the same answer means nothing to recompute.
fn fingerprint(root: &Path, files: &[String]) -> String {
    let present = files.iter().filter(|f| root.join(f).is_file());
    let mut args = vec!["hash-object", "--"];
    args.extend(present.map(String::as_str));
    format!("{}\n{}", files.join("\n"), git(&args, root))
}

/// Which calls are named, without line numbers: an edit elsewhere in a file moves them.
fn identity(effects: &[Effect]) -> String {
    let calls = effects.iter().flat_map(|e| {
        let each = e.callers.iter();
        each.map(move |c| format!("{}:{:?}:{}:{:?}", e.name, e.kind, c.file, c.within))
    });
    let mut calls: Vec<String> = calls.collect();
    calls.sort();
    calls.join("\n")
}

/// Sessions remembered before the record starts over: an old session at worst sees its
/// notice again.
const SESSIONS: usize = 20;

/// The record as an object of sessions, whatever the file held.
fn kept(seen: Value) -> Value {
    match seen {
        Value::Object(map) if map.len() < SESSIONS => Value::Object(map),
        _ => json!({}),
    }
}

/// The notice for `session`'s changes to `files`, unless it already saw these calls.
pub fn graph_notice(root: &Path, cfg: &Config, session: &str, files: &[String]) -> Option<String> {
    if !cfg.checks.graph {
        return None;
    }
    let path = state_dir(root).join("graph-notices.json");
    let mut seen = kept(read_json(&path));
    let print = fingerprint(root, files);
    if seen[session]["files"] == print.as_str() {
        return None;
    }
    let effects = graph::impact(root, "HEAD", files);
    let calls = identity(&effects);
    let fresh = !effects.is_empty() && seen[session]["calls"] != calls.as_str();
    seen[session] = json!({"files": print, "calls": calls});
    let _ = std::fs::write(&path, seen.to_string());
    fresh.then(|| graph::describe(&effects, SHOWN).join("\n"))
}

#[cfg(test)]
#[path = "graph_test.rs"]
mod tests;
