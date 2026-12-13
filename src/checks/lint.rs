//! Linters by language and secret scanning: only the tools that are installed run.

use super::Findings;
use crate::util::{run, which};
use std::collections::BTreeMap;
use std::path::Path;

type Linter = (&'static str, &'static [&'static str]);

const RUFF: &[Linter] = &[
    (
        "ruff",
        &["ruff", "check", "--quiet", "--output-format", "concise"],
    ),
    ("ruff", &["ruff", "format", "--check", "--quiet"]),
];
const BIOME: &[Linter] = &[("biome", &["biome", "lint", "--max-diagnostics=20"])];
const SHELLCHECK: &[Linter] = &[("shellcheck", &["shellcheck", "-f", "gcc"])];
const GOFMT: &[Linter] = &[("gofmt", &["gofmt", "-l"])];
const RUSTFMT: &[Linter] = &[("rustfmt", &["rustfmt", "--check", "--edition", "2024"])];
const RUBOCOP: &[Linter] = &[(
    "rubocop",
    &["rubocop", "--format", "emacs", "--force-exclusion"],
)];
const DART: &[Linter] = &[(
    "dart",
    &["dart", "format", "--output=none", "--set-exit-if-changed"],
)];
const ACTIONLINT: &[Linter] = &[("actionlint", &["actionlint", "-oneline"])];
const HADOLINT: &[Linter] = &[("hadolint", &["hadolint"])];

/// The linters for a kind of file; their file arguments are appended.
fn linters(kind: &str) -> &'static [Linter] {
    match kind {
        "py" => RUFF,
        "js" | "ts" | "tsx" | "jsx" | "mjs" | "cjs" | "json" | "jsonc" | "css" => BIOME,
        "sh" | "bash" => SHELLCHECK,
        "go" => GOFMT,
        "rs" => RUSTFMT,
        "rb" => RUBOCOP,
        "dart" => DART,
        "workflow" => ACTIONLINT,
        "Dockerfile" => HADOLINT,
        _ => &[],
    }
}

pub(super) fn file_kind(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    if name.starts_with("Dockerfile") {
        return "Dockerfile";
    }
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let workflow = format!("/{path}").contains("/.github/workflows/");
    match ext {
        "yml" | "yaml" if workflow => "workflow",
        _ => ext,
    }
}

/// Files grouped by the installed linter that reads them, so each tool runs once.
fn by_linter<'a>(root: &Path, files: &'a [String]) -> BTreeMap<Linter, Vec<&'a str>> {
    let mut groups: BTreeMap<Linter, Vec<&str>> = BTreeMap::new();
    let existing = files.iter().filter(|f| root.join(f).is_file());
    for file in existing {
        let installed = linters(file_kind(file))
            .iter()
            .filter(|(tool, _)| which(tool));
        for linter in installed {
            groups.entry(*linter).or_default().push(file);
        }
    }
    groups
}

fn run_linter(root: &Path, (tool, argv): Linter, files: &[&str]) -> Option<String> {
    let cmd: Vec<&str> = argv.iter().chain(files).copied().collect();
    let out = run(&cmd, root, 60);
    if out.ok() {
        return None;
    }
    let detail = if out.text.is_empty() {
        format!("failed on: {}", files.join(" "))
    } else {
        out.text
    };
    Some(format!(
        "[{tool}] {}",
        detail.replace('\n', &format!("\n[{tool}] "))
    ))
}

/// Run the installed linters over the files that exist, one call per tool.
pub fn lint(root: &Path, files: &[String]) -> Findings {
    let mut res = Findings::default();
    for (linter, group) in by_linter(root, files) {
        if let Some(problem) = run_linter(root, linter, &group) {
            res.fail(problem);
        }
    }
    res
}

const GITLEAKS_QUIET: [&str; 4] = ["--no-banner", "--redact", "--log-level", "warn"];

fn gitleaks(root: &Path, args: &[&str]) -> Option<String> {
    let cmd: Vec<&str> = ["gitleaks"]
        .iter()
        .chain(args)
        .chain(&GITLEAKS_QUIET)
        .copied()
        .collect();
    let out = run(&cmd, root, 60);
    (out.code == 1).then_some(out.text)
}

pub fn secrets_staged(root: &Path) -> Findings {
    let mut res = Findings::default();
    if !which("gitleaks") {
        res.note("gitleaks not installed: secrets not scanned".into());
    } else if let Some(found) = gitleaks(root, &["git", "--pre-commit", "--staged"]) {
        res.fail(format!("[gitleaks] secret in the stage:\n{found}"));
    }
    res
}

pub fn secrets_files(root: &Path, files: &[String]) -> Findings {
    let mut res = Findings::default();
    if !which("gitleaks") {
        return res;
    }
    for file in files.iter().filter(|f| root.join(f).is_file()) {
        if let Some(found) = gitleaks(root, &["dir", file]) {
            res.fail(format!("[gitleaks] secret in {file}:\n{found}"));
        }
    }
    res
}

#[cfg(test)]
#[path = "lint_test.rs"]
mod tests;
