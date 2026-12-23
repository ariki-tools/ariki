//! Opengrep at push, with the project's own rules (ariki ships none: the public rule sets
//! carry licenses ariki cannot pass on). Only what the push adds is reported
//! (`--baseline-commit`). Semgrep runs the same rules when opengrep is not installed.

use super::Findings;
use super::tool::{Linter, run_tool};
use crate::config::Scanner;
use crate::project::mise;
use crate::util::{git, git_output, run, which};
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
    if files.is_empty() {
        return Findings::default();
    }
    let Some(tool) = engine(root) else {
        let mut res = Findings::default();
        res.skipped(
            "opengrep/semgrep",
            format!("{rules} found, but neither opengrep nor semgrep is installed"),
        );
        return res;
    };
    let head = ["--config", rules, "--baseline-commit", base, "--"];
    let args: Vec<&str> = head
        .into_iter()
        .chain(files.iter().map(String::as_str))
        .collect();
    run_tool(root, root, tool, &args)
}

fn clean_head(root: &Path) -> Result<String, String> {
    let head = git(&["rev-parse", "--verify", "HEAD"], root);
    let status = git_output(
        &["status", "--porcelain", "--untracked-files=all"],
        root,
        60,
    );
    if !status.ok() || !status.text.is_empty() || head.is_empty() {
        return Err(
            "Required scan needs a clean checkout with a commit. Review git status first.".into(),
        );
    }
    Ok(head)
}

fn project_rules(root: &Path, name: &str) -> Result<String, String> {
    let rules = format!(".{name}.yml");
    let entry = git(&["ls-tree", "HEAD", "--", &rules], root);
    let regular = entry.starts_with("100644 blob ") || entry.starts_with("100755 blob ");
    if !regular
        || !root
            .join(&rules)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file())
    {
        return Err(format!(
            "Required {name} scan needs project rules. Commit {rules} as a regular file."
        ));
    }
    Ok(rules)
}

fn scan_project(root: &Path, scanner: Scanner) -> Result<(), String> {
    let name = scanner.name();
    let head = clean_head(root)?;
    let rules = project_rules(root, name)?;
    let (_, argv) = match scanner {
        Scanner::Semgrep => SEMGREP,
        Scanner::Opengrep => OPENGREP,
    };
    let command = mise::command(root, name, argv);
    let args: Vec<_> = command
        .iter()
        .map(String::as_str)
        .chain(["--strict", "--config", rules.as_str(), "--", "."])
        .collect();
    let out = run(&args, root, 120);
    if clean_head(root)? != head {
        return Err("HEAD changed during the scan. Retry in a clean checkout.".into());
    }
    match out.code {
        0 => Ok(()),
        1 => Err(format!(
            "{name} reported problems. Review locally with `{name} scan --strict --config {rules} .`."
        )),
        124 => Err(format!("Required {name} scan timed out after 120 seconds.")),
        127 => Err(format!(
            "Cannot start {name}. Install the required scanner and check `{name} --version`."
        )),
        code => Err(format!(
            "Required {name} scan failed (exit {code}). Check the installed version and {rules}."
        )),
    }
}

pub(super) fn required(root: &Path, scanner: Scanner) -> Findings {
    let mut res = Findings::default();
    match scan_project(root, scanner) {
        Ok(()) => res.skipped(
            "opengrep/semgrep",
            format!("{} project scan passed", scanner.name()),
        ),
        Err(reason) => res.fail(reason),
    }
    res
}
