//! `ariki setup`: what this machine needs for the repository at hand, and how to get it.
//!
//! Required: git ≥ 2.54 and kimün ≥ 0.53 (the code-health score). Recommended: gitleaks, and
//! the linter of each language the repository uses (from eligible Git paths), unless the project
//! already chose its own (eslint, prettier, black: those come from the project). It installs
//! with Homebrew or cargo, never with sudo; for other package managers it prints the commands.

mod catalog;
mod probe;
mod targets;
use crate::util::{run, which};
pub use catalog::{GIT, KIMUN, Tool, wanted};
pub use probe::version;
pub(crate) use probe::version_flag;
use probe::{outdated, usable};
use std::path::Path;

fn via(manager: &str, package: &str, argv: &[&str]) -> Option<Vec<String>> {
    let usable = which(manager) && !package.is_empty();
    usable.then(|| {
        argv.iter()
            .chain(&[package])
            .map(|s| s.to_string())
            .collect()
    })
}

/// The command that installs a tool here, if this machine has a way.
fn install_command(tool: &Tool) -> Option<Vec<String>> {
    via("brew", tool.brew, &["brew", "install"])
        .or_else(|| via("cargo", tool.cargo, &["cargo", "install", "--locked"]))
}

pub enum Step {
    Ok(String),
    Install(Vec<String>),
    Manual(String),
}

fn step(tool: &Tool) -> Step {
    let present = which(tool.bin);
    let stale = present.then(|| outdated(tool)).flatten();
    if present && stale.is_none() {
        return Step::Ok(format!("✓ {:11} {}", tool.bin, tool.why));
    }
    let manual = stale.unwrap_or_else(|| format!("{} missing ({})", tool.bin, tool.why));
    match install_command(tool) {
        Some(cmd) => Step::Install(cmd),
        None => Step::Manual(format!("{manual}: install it with your package manager")),
    }
}

pub fn plan(root: Option<&Path>) -> Vec<(Tool, Step)> {
    wanted(root)
        .into_iter()
        .map(|t| {
            let s = step(&t);
            (t, s)
        })
        .collect()
}

/// Show one step and, with `apply`, carry it out; true when the tool is there afterwards.
fn perform(tool: &Tool, step: &Step, apply: bool) -> bool {
    match step {
        Step::Ok(line) => println!("  {line}"),
        Step::Manual(why) => println!("  ✗ {why}"),
        Step::Install(cmd) if !apply => println!("  → {}   ({})", cmd.join(" "), tool.why),
        Step::Install(cmd) => return install(tool, cmd),
    }
    matches!(step, Step::Ok(_))
}

fn install(tool: &Tool, cmd: &[String]) -> bool {
    println!("  ⇣ {}", cmd.join(" "));
    let argv: Vec<&str> = cmd.iter().map(String::as_str).collect();
    let installed = run(&argv, Path::new("."), 1800).ok();
    let ready = installed && usable(tool);
    if !ready {
        println!(
            "  ✗ {} unavailable after install. Check your package manager and PATH.",
            tool.bin
        );
    }
    ready
}

/// Install prerequisites first. Recompute language needs after bootstrap.
pub fn setup(root: Option<&Path>, apply: bool) -> bool {
    let mut ready = true;
    for tool in [GIT, KIMUN] {
        ready &= perform(&tool, &step(&tool), apply);
    }
    let (tools, complete) = catalog::recommended(root);
    if !complete {
        eprintln!("{INCOMPLETE}");
    }
    for tool in tools {
        perform(&tool, &step(&tool), apply);
    }
    ready && complete
}

#[cfg(test)]
#[path = "setup_test.rs"]
mod tests;

const INCOMPLETE: &str =
    "Language tool plan incomplete. Check Git inventory, symlinks and project settings.";

pub(crate) fn language_summary(root: &Path) -> String {
    let Ok(plan) = targets::plan(root) else {
        return INCOMPLETE.into();
    };
    if plan.incomplete {
        return INCOMPLETE.into();
    }
    let names: Vec<_> = plan.tools.iter().map(|t| t.bin).collect();
    if names.is_empty() {
        return "Language packages in setup: none".into();
    }
    format!("Language packages in setup: {}", names.join(", "))
}
