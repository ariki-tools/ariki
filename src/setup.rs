//! `ariki setup`: what this machine needs for the repository at hand, and how to get it.
//!
//! Required: git ≥ 2.54 and kimün ≥ 0.53 (the code-health score). Recommended: gitleaks, and
//! the linter of each language the repository uses (read from `km loc`), unless the project
//! already chose its own (eslint, prettier, black: those come from the project). It installs
//! with Homebrew or cargo, never with sudo; for other package managers it prints the commands.

use crate::project::Style;
use crate::util::{run, which};
use std::path::Path;

/// A tool: the binary to look for, why, and how each installer provides it.
pub struct Tool {
    pub bin: &'static str,
    pub why: &'static str,
    pub brew: &'static str,
    pub cargo: &'static str,
}

const fn tool(
    bin: &'static str,
    why: &'static str,
    brew: &'static str,
    cargo: &'static str,
) -> Tool {
    Tool {
        bin,
        why,
        brew,
        cargo,
    }
}

pub const GIT: Tool = tool("git", "required: named hooks need 2.54+", "git", "");
pub const KIMUN: Tool = tool(
    "km",
    "required: code-health score",
    "lnds/kimun/kimun",
    "kimun",
);
const GITLEAKS: Tool = tool("gitleaks", "secrets in the stage", "gitleaks", "");
const JUST: Tool = tool(
    "just",
    "project tasks: just test, just lint",
    "just",
    "just",
);
const AST_GREP: Tool = tool(
    "ast-grep",
    "agent-mistake rules, code graph",
    "ast-grep",
    "ast-grep",
);

/// The linter ariki runs for a language `km loc` reports.
fn linter_for(language: &str) -> Option<Tool> {
    Some(match language {
        "Python" => tool("ruff", "Python lint and format", "ruff", ""),
        "JavaScript" | "TypeScript" | "JSX" | "TSX" | "JSON" | "CSS" => {
            tool("biome", "JS/TS/JSON/CSS lint", "biome", "")
        }
        "Shell" | "Bourne Shell" | "Bash" | "Zsh" => {
            tool("shellcheck", "shell lint", "shellcheck", "")
        }
        "Ruby" => tool("rubocop", "Ruby lint", "rubocop", ""),
        "Dockerfile" => tool("hadolint", "Dockerfile lint", "hadolint", ""),
        "YAML" => tool("actionlint", "GitHub workflow lint", "actionlint", ""),
        _ => return None,
    })
}

/// Languages of the repository, by lines of code.
fn languages(root: &Path) -> Vec<String> {
    let out = run(&["km", "loc", "--format", "json"], root, 60);
    let data: serde_json::Value = serde_json::from_str(&out.text).unwrap_or_default();
    let names = data["languages"].as_array().into_iter().flatten();
    names
        .filter_map(|l| l["name"].as_str().map(String::from))
        .collect()
}

/// Linters the project's own style config replaces.
fn replaced(tool: &Tool, style: &Style) -> bool {
    tool.bin == "biome" && style.own_js()
}

/// Everything ariki can use here, required first.
pub fn wanted(root: Option<&Path>) -> Vec<Tool> {
    let mut tools = vec![GIT, KIMUN, GITLEAKS, JUST, AST_GREP];
    let style = root.map(Style::detect).unwrap_or_default();
    if style.black_not_ruff() {
        tools.push(tool("black", "your Python formatter", "black", ""));
    }
    let langs = root
        .filter(|_| which("km"))
        .map(languages)
        .unwrap_or_default();
    let linters = langs.iter().filter_map(|l| linter_for(l));
    for tool in linters.filter(|t| !replaced(t, &style)) {
        if !tools.iter().any(|t| t.bin == tool.bin) {
            tools.push(tool);
        }
    }
    tools
}

/// (major, minor) of the first version number a tool prints.
pub fn version(bin: &str, flag: &str) -> Option<(u32, u32)> {
    let out = run(&[bin, flag], Path::new("."), 10);
    let word = out
        .text
        .split_whitespace()
        .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
    let mut parts = word
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|p| p.parse().ok());
    Some((parts.next()?, parts.next().unwrap_or(0)))
}

/// Why a present tool still needs attention.
fn outdated(tool: &Tool) -> Option<String> {
    let (flag, min) = match tool.bin {
        "git" => ("--version", (2, 54)),
        "km" => ("--version", (0, 53)),
        _ => return None,
    };
    let found = version(tool.bin, flag)?;
    (found < min).then(|| {
        format!(
            "{} {}.{} is older than {}.{}",
            tool.bin, found.0, found.1, min.0, min.1
        )
    })
}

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
        Step::Install(cmd) => {
            println!("  ⇣ {}", cmd.join(" "));
            let argv: Vec<&str> = cmd.iter().map(String::as_str).collect();
            return run(&argv, Path::new("."), 1800).ok();
        }
    }
    matches!(step, Step::Ok(_))
}

/// Print the plan and, with `apply`, run the installs. False when something required is
/// still missing.
pub fn setup(root: Option<&Path>, apply: bool) -> bool {
    let results = plan(root).into_iter().map(|(tool, step)| {
        (
            tool.why.starts_with("required"),
            perform(&tool, &step, apply),
        )
    });
    results
        .collect::<Vec<_>>()
        .into_iter()
        .all(|(required, done)| done || !required)
}

#[cfg(test)]
#[path = "setup_test.rs"]
mod tests;
