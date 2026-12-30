//! `ariki doctor`: which tools are installed, and what this repository has wired.

use super::exposure::versioned_includes;
use super::githooks::installed;
use super::stack_lines::stack_lines;
use crate::adapters::Agent;
use crate::util::{git, run, which};
use crate::wiring;
use std::path::Path;

const TOOLS: [(&str, &str, &str); 19] = [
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
    ("ast-grep", "--version", "agent-mistake rules, code graph"),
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
    (
        "semgrep",
        "--version",
        "SAST at push with your rules, when opengrep is missing",
    ),
];

fn version(name: &str, flag: &str) -> Option<String> {
    let out = run(&[name, flag], Path::new("."), 10);
    out.ok().then_some(())?;
    let line = out
        .text
        .lines()
        .find(|l| l.chars().any(|c| c.is_ascii_digit()))?;
    Some(line.chars().take(40).collect())
}

fn tool_line((name, flag, note): (&str, &str, &str)) -> String {
    let (mark, version) = match which(name).then(|| version(name, flag)) {
        Some(Some(v)) => ("✓", v),
        Some(None) => ("✗", "version probe failed".into()),
        None => ("✗", "missing".into()),
    };
    format!("  {mark} {name:13} {version:42} {note}")
}

fn wired(root: &Path) -> Vec<(String, bool)> {
    let included = installed(root);
    let files =
        [".ariki.toml", ".kimun.toml", "AGENTS.md"].map(|f| (f.to_string(), root.join(f).exists()));
    let agents = Agent::ALL.map(|a| {
        (
            format!("{} hooks", a.name()),
            wiring::health::wired(a, root),
        )
    });
    std::iter::once(("complete Ariki named Git hooks".to_string(), included))
        .chain(files)
        .chain(agents)
        .collect()
}

/// Whether a push runs the project's tests. The command itself stays out of the report.
fn test_line(root: &Path) -> Option<String> {
    let Ok(cfg) = crate::config::load(Some(root)) else {
        return Some("  ✗ tests before push: unknown, .ariki.toml cannot be read".into());
    };
    if !cfg.checks.test.trim().is_empty() {
        return Some("  ✓ tests before push".into());
    }
    crate::project::missing_tests(root, "").map(|why| format!("  ⚠ no tests before push: {why}"))
}

fn repo_lines(root: &Path) -> Vec<String> {
    let mut out = vec![format!("\nrepository {}", root.display())];
    out.extend(
        wired(root)
            .iter()
            .map(|(name, ok)| format!("  {} {name}", if *ok { "✓" } else { "·" })),
    );
    for (key, file) in versioned_includes(root) {
        out.push(format!(
            "  ⚠ {key} = {file}: a file in the working tree feeds your git config; any branch can set core.fsmonitor or hooks through it and run code on checkout. Remove it: git config --local --unset-all {key} {file}"
        ));
    }
    out.push(crate::setup::language_summary(root));
    out.extend(test_line(root));
    out.extend(stack_lines(root));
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
