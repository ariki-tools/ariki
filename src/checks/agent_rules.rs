//! Mistakes coding agents make and linters miss: focused or skipped tests, swallowed errors,
//! debugger calls and placeholder stubs left behind. ast-grep runs ariki's rules
//! (`templates/agent-rules.yml`) and the project's own (`sgconfig.yml`), and only what lands on
//! the lines the change adds is reported: errors fail, warnings inform.

use super::added::{added, covers};
use super::{Findings, Source};
use crate::util::{run, which};
use serde_json::Value;
use std::path::Path;

const RULES: &str = include_str!("../../templates/agent-rules.yml");

/// ast-grep prints its matches as one JSON array on stdout; anything after it is its summary.
pub(super) fn matches(output: &str) -> Vec<Value> {
    let start = output.find('[').unwrap_or(output.len());
    let mut stream = serde_json::Deserializer::from_str(&output[start..]).into_iter::<Value>();
    match stream.next() {
        Some(Ok(Value::Array(items))) => items,
        _ => vec![],
    }
}

fn scan(root: &Path, files: &[&str], ours: bool) -> Vec<Value> {
    let mut argv = vec!["ast-grep", "scan", "--json=compact"];
    if ours {
        argv.extend(["--inline-rules", RULES]);
    }
    argv.extend(files);
    matches(&run(&argv, root, 60).text)
}

fn line(hit: &Value) -> usize {
    hit["range"]["start"]["line"].as_u64().unwrap_or(0) as usize + 1
}

fn describe(hit: &Value) -> String {
    format!(
        "[ast-grep] {}:{} {} ({})",
        hit["file"].as_str().unwrap_or(""),
        line(hit),
        hit["message"].as_str().unwrap_or(""),
        hit["ruleId"].as_str().unwrap_or("")
    )
}

fn existing<'a>(root: &Path, files: &'a [String]) -> Vec<&'a str> {
    let present = files.iter().filter(|f| root.join(f).is_file());
    present.map(String::as_str).collect()
}

/// ariki's rules, then the project's own when it has an `sgconfig.yml`.
fn hits(root: &Path, files: &[&str]) -> Vec<Value> {
    let mut all = scan(root, files, true);
    if root.join("sgconfig.yml").is_file() {
        all.extend(scan(root, files, false));
    }
    all
}

/// Only what lands on added lines: errors fail, the rest informs.
fn report(root: &Path, hits: Vec<Value>, source: Source) -> Findings {
    let mut res = Findings::default();
    let added_by = |hit: &Value| {
        covers(
            &added(root, hit["file"].as_str().unwrap_or(""), source),
            line(hit),
        )
    };
    for hit in hits.into_iter().filter(added_by) {
        if hit["severity"] == "error" {
            res.fail(describe(&hit));
        } else {
            res.note(describe(&hit));
        }
    }
    res
}

/// Run the rules over `files`, keeping what lands on lines the change adds.
pub fn agent_rules(root: &Path, files: &[String], source: Source) -> Findings {
    let present = existing(root, files);
    if present.is_empty() || !which("ast-grep") {
        return Findings::default();
    }
    report(root, hits(root, &present), source)
}

#[cfg(test)]
#[path = "agent_rules_test.rs"]
mod tests;
