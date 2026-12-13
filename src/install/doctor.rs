//! `ariki doctor`: which tools are installed, and what this repository has wired.

use super::githooks::INCLUDE;
use crate::adapters::Agent;
use crate::util::{git, run, which};
use crate::wiring;
use std::path::Path;

const TOOLS: [(&str, &str, &str); 18] = [
    (
        "km",
        "--version",
        "required · code-health score · brew install lnds/kimun/kimun",
    ),
    ("git", "--version", "required · named hooks need 2.54+"),
    ("claude", "--version", "agent"),
    ("codex", "--version", "agent · npm i -g @openai/codex"),
    ("agy", "--version", "agent"),
    (
        "cursor-agent",
        "--version",
        "agent · hooks need a 2026 build",
    ),
    (
        "lonko",
        "--version",
        "watch Claude Code sessions · github.com/lnds/lonko",
    ),
    ("gitleaks", "version", "secrets in the stage"),
    ("just", "--version", "project tasks: just test, just lint"),
    ("gh", "--version", "ariki ci --signoff"),
    ("shellcheck", "--version", "shell"),
    ("ruff", "--version", "python"),
    (
        "black",
        "--version",
        "python, when the project formats with it",
    ),
    (
        "biome",
        "--version",
        "js/ts/json/css, unless the project uses eslint/prettier",
    ),
    ("rubocop", "--version", "ruby"),
    ("actionlint", "-version", "github workflows"),
    ("hadolint", "--version", "dockerfiles"),
    ("semgrep", "--version", "optional deep SAST in CI"),
];

fn version(name: &str, flag: &str) -> String {
    let out = run(&[name, flag], Path::new("."), 10);
    let line = out
        .text
        .lines()
        .find(|l| l.chars().any(|c| c.is_ascii_digit()))
        .unwrap_or("?");
    line.chars().take(40).collect()
}

fn tool_line((name, flag, note): (&str, &str, &str)) -> String {
    let (mark, version) = if which(name) {
        ("✓", version(name, flag))
    } else {
        ("✗", "missing".into())
    };
    format!("  {mark} {name:13} {version:42} {note}")
}

fn wired(root: &Path) -> Vec<(String, bool)> {
    let included = git(&["config", "--get-all", "include.path"], root)
        .lines()
        .any(|l| l == INCLUDE);
    let has =
        |rel: &str| std::fs::read_to_string(root.join(rel)).is_ok_and(|t| t.contains("ariki hook"));
    let files =
        [".ariki.toml", ".kimun.toml", "AGENTS.md"].map(|f| (f.to_string(), root.join(f).exists()));
    let agents = Agent::ALL.map(|a| (format!("{} hooks", a.name()), has(wiring::hook_file(a))));
    std::iter::once(("named git hooks included".to_string(), included))
        .chain(files)
        .chain(agents)
        .collect()
}

fn repo_lines(root: &Path) -> Vec<String> {
    let mut out = vec![format!("\nrepository {}", root.display())];
    out.extend(
        wired(root)
            .iter()
            .map(|(name, ok)| format!("  {} {name}", if *ok { "✓" } else { "·" })),
    );
    let listed = git(&["hook", "list", "pre-commit"], root);
    if !listed.is_empty() {
        out.push(format!(
            "  pre-commit runs: {}",
            listed.split_whitespace().collect::<Vec<_>>().join(", ")
        ));
    }
    out
}

pub fn doctor(root: Option<&Path>) -> String {
    let tools = TOOLS.into_iter().map(tool_line);
    let repo = root.map(repo_lines).unwrap_or_default();
    std::iter::once("tools".to_string())
        .chain(tools)
        .chain(repo)
        .collect::<Vec<_>>()
        .join("\n")
}
