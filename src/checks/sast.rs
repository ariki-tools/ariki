//! Opengrep at push, with the project's own rules (ariki ships none: the public rule sets
//! carry licenses ariki cannot pass on). Only what the push adds is reported
//! (`--baseline-commit`). Semgrep runs the same rules when opengrep is not installed.

use super::Findings;
use super::tool::{Linter, run_tool};
use crate::project::mise;
use crate::util::which;
use std::path::Path;

pub(super) const RULES: [&str; 6] = [
    ".opengrep.yml",
    ".opengrep.yaml",
    ".opengrep",
    ".semgrep.yml",
    ".semgrep.yaml",
    ".semgrep",
];
const OPENGREP: Linter = (
    "opengrep",
    &["opengrep", "scan", "--error", "--quiet", "--emacs"],
);
const SEMGREP: Linter = (
    "semgrep",
    &[
        "semgrep",
        "scan",
        "--error",
        "--quiet",
        "--emacs",
        "--metrics=off",
    ],
);

/// Opengrep when the project pins it or it is installed, else semgrep.
fn engine(root: &Path) -> Option<Linter> {
    let opengrep = mise::pinned(root, "opengrep") || which("opengrep");
    [(opengrep, OPENGREP), (which("semgrep"), SEMGREP)]
        .into_iter()
        .find_map(|(here, tool)| here.then_some(tool))
}

/// The project's rules over the files the push changes, new findings only.
pub fn opengrep(root: &Path, base: &str, files: &[String]) -> Findings {
    let Some(rules) = RULES.iter().find(|r| root.join(r).exists()) else {
        return Findings::default();
    };
    let Some(tool) = engine(root) else {
        let mut res = Findings::default();
        res.note(format!(
            "{rules} found, but neither opengrep nor semgrep is installed"
        ));
        return res;
    };
    if files.is_empty() {
        return Findings::default();
    }
    let head = ["--config", rules, "--baseline-commit", base, "--"];
    let args: Vec<&str> = head
        .into_iter()
        .chain(files.iter().map(String::as_str))
        .collect();
    run_tool(root, root, tool, &args)
}
