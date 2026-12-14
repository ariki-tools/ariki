//! What kimün knows of a change: the public functions it removes and the files that still
//! call them, in the languages kimün tells functions in (Python and Elixir, Go next). The
//! change is handed over as a patch, so kimün judges exactly the files asked about.

use super::altered::Kind;
use super::impact::Effect;
use super::scan::Caller;
use crate::util::{git, run_with, which};
use serde_json::Value;
use std::path::Path;

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().to_string()
}

fn caller(c: &Value) -> Caller {
    let calls = c["calls"].as_array().into_iter().flatten().map(text);
    Caller {
        file: text(&c["file"]),
        line: 0,
        within: None,
        calls: calls.collect(),
    }
}

fn effect(r: &Value) -> Option<Effect> {
    let name = r["function"].as_str()?.to_string();
    let callers: Vec<Caller> = r["callers"].as_array()?.iter().map(caller).collect();
    (!callers.is_empty()).then(|| Effect {
        name,
        kind: Kind::Removed,
        at: text(&r["file"]),
        callers,
        common: false,
    })
}

/// The removed functions in `km impact`'s JSON, whatever kimün logged around it.
pub(super) fn parse(output: &str) -> Vec<Effect> {
    let start = output.find('{').unwrap_or(output.len());
    let mut values = serde_json::Deserializer::from_str(&output[start..]).into_iter::<Value>();
    let report = values.next().and_then(Result::ok).unwrap_or(Value::Null);
    let removed = report["structural"]["removed"]
        .as_array()
        .into_iter()
        .flatten();
    removed.filter_map(effect).collect()
}

/// What kimün says the changes to `files` since `base` remove and leave called.
pub fn removed(root: &Path, base: &str, files: &[String]) -> Vec<Effect> {
    if files.is_empty() || base.starts_with('-') || !which("km") {
        return vec![];
    }
    let mut args = vec!["diff", base, "--"];
    args.extend(files.iter().map(String::as_str));
    let patch = format!("{}\n", git(&args, root));
    if patch.trim().is_empty() {
        return vec![];
    }
    let km = ["km", "impact", "--diff", "-", "--format", "json"];
    let out = run_with(&km, Some(root), Some(&patch), 30);
    if !out.ok() {
        return vec![];
    }
    parse(&out.text)
}

#[cfg(test)]
#[path = "kimun_test.rs"]
mod tests;
