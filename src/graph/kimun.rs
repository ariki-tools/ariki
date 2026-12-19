//! What kimün knows of a change: the public functions it removes and the files that still
//! call them, in the languages kimün tells functions in. The change is handed over as a
//! patch, so kimün judges exactly the files asked about.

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

/// A removed function still called; a deleted file still imported is named by its path.
fn effect(r: &Value) -> Option<Effect> {
    let file = text(&r["file"]);
    let name = r["function"]
        .as_str()
        .map_or_else(|| file.clone(), str::to_string);
    let callers: Vec<Caller> = r["callers"].as_array()?.iter().map(caller).collect();
    let effect = Effect {
        name,
        kind: Kind::Removed,
        at: file,
        callers,
        common: false,
    };
    (!effect.callers.is_empty()).then_some(effect)
}

/// What kimün answered for a change: the removed functions still called, and the files whose
/// language it tells functions in, where its answer stands for the whole file.
#[derive(Debug, Default)]
pub struct Told {
    pub effects: Vec<Effect>,
    pub covered: Vec<String>,
}

/// `km impact`'s JSON report, after whatever kimün logged before it.
fn report(output: &str) -> Value {
    let start = match output.starts_with('{') {
        true => 0,
        false => output.find("\n{").map_or(output.len(), |i| i + 1),
    };
    let mut values = serde_json::Deserializer::from_str(&output[start..]).into_iter::<Value>();
    values.next().and_then(Result::ok).unwrap_or(Value::Null)
}

/// Why kimün did not narrow a file and yet read its functions: what it reports removed
/// there stands. A file it did not read (another language, a new file, no lines known) is
/// left to name matching. kimün 0.54 and later names the cause as a stable code.
const READ: [&str; 5] = ["deleted", "outside", "compile_time", "unread", "routes"];

/// The same causes in the words of older kimün releases, which gave no code.
const READ_WORDS: [&str; 5] = [
    "deleted",
    "is outside every function",
    "read when the module compiles",
    "which no function reads",
    "read when the router compiles",
];

/// A changed file kimün read the functions of: narrowed, or for a cause that still read them.
fn covered(n: &Value) -> Option<String> {
    let read = match (n["cause"].as_str(), n["reason"].as_str()) {
        (Some(cause), _) => READ.contains(&cause),
        (None, Some(reason)) => READ_WORDS.iter().any(|known| reason.ends_with(known)),
        (None, None) => true,
    };
    read.then(|| text(&n["file"]))
}

pub(super) fn parse(output: &str) -> Told {
    let report = report(output);
    let list = |key: &str| {
        report["structural"][key]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };
    Told {
        effects: list("removed").iter().filter_map(effect).collect(),
        covered: list("narrowing").iter().filter_map(covered).collect(),
    }
}

/// What kimün says the changes to `files` since `base` remove and leave called; nothing
/// when kimün is missing or fails, and name matching answers alone.
pub fn removed(root: &Path, base: &str, files: &[String]) -> Told {
    if files.is_empty() || base.starts_with('-') || !which("km") {
        return Told::default();
    }
    let mut args = vec!["diff", base, "--"];
    args.extend(files.iter().map(String::as_str));
    let patch = format!("{}\n", git(&args, root));
    let km = ["km", "impact", "--diff", "-", "--format", "json"];
    match patch.trim().is_empty() {
        true => Told::default(),
        false => parse(&run_with(&km, Some(root), Some(&patch), 30).text),
    }
}

#[cfg(test)]
#[path = "kimun_test.rs"]
mod tests;
