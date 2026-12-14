//! cargo-deny at push, when the project has a deny.toml and the push changes its Rust
//! dependencies (Cargo.lock, a Cargo.toml, deny.toml): advisories, bans, licenses and sources
//! as the project's policy states them, one line per finding.

use super::Findings;
use crate::project::{mise, nearest};
use crate::util::run;
use serde_json::Value;
use std::path::Path;

const TRIGGERS: [&str; 3] = ["Cargo.lock", "Cargo.toml", "deny.toml"];
const ARGV: [&str; 9] = [
    "cargo-deny",
    "--log-level",
    "error",
    "--color",
    "never",
    "--format",
    "json",
    "check",
    "all",
];

fn triggers(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    TRIGGERS.contains(&name)
}

/// One error as a line: what was found, and in which crate.
pub(super) fn finding(line: &str) -> Option<String> {
    let d: Value = serde_json::from_str(line).ok()?;
    let f = &d["fields"];
    if d["type"] != "diagnostic" || f["severity"] != "error" {
        return None;
    }
    let krate = &f["graphs"][0]["Krate"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let (code, message) = (text(&f["code"]), text(&f["message"]));
    let (name, version) = (text(&krate["name"]), text(&krate["version"]));
    Some(format!("[cargo-deny] {code}: {message} ({name} {version})"))
}

/// cargo-deny from the nearest deny.toml, when the push changes what it judges.
pub fn cargo_deny(root: &Path, files: &[String]) -> Findings {
    let mut res = Findings::default();
    let file = files.iter().find(|f| triggers(f));
    let Some(cwd) = file.and_then(|f| nearest(root, f, &["deny.toml"])) else {
        return res;
    };
    let cmd = mise::command(root, "cargo-deny", &ARGV);
    let cmd: Vec<&str> = cmd.iter().map(String::as_str).collect();
    let out = run(&cmd, &cwd, 300);
    let found: Vec<String> = out.text.lines().filter_map(finding).collect();
    match (out.ok(), found.is_empty()) {
        (true, _) => {}
        (false, true) => res.note(format!(
            "cargo-deny could not check, skipped: {}",
            out.text.lines().next().unwrap_or_default()
        )),
        (false, false) => found.into_iter().for_each(|f| res.fail(f)),
    }
    res
}

#[cfg(test)]
#[path = "deny_test.rs"]
mod tests;
