//! Linters by language and secret scanning: only the tools that are installed run, and
//! the project's own choices win (its eslint over biome, its black over `ruff format`).

use super::Findings;
use crate::project::Style;
use crate::util::{run, which};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

type Linter = (&'static str, &'static [&'static str]);

const RUFF: &[Linter] = &[
    (
        "ruff",
        &["ruff", "check", "--quiet", "--output-format", "concise"],
    ),
    ("ruff format", &["ruff", "format", "--check", "--quiet"]),
];
const RUFF_BLACK: &[Linter] = &[
    (
        "ruff",
        &["ruff", "check", "--quiet", "--output-format", "concise"],
    ),
    ("black", &["black", "--check", "--quiet"]),
];
const BIOME: &[Linter] = &[("biome", &["biome", "lint", "--max-diagnostics=20"])];
const OWN_JS: &[Linter] = &[
    ("eslint", &["node_modules/.bin/eslint", "--no-warn-ignored"]),
    (
        "prettier",
        &[
            "node_modules/.bin/prettier",
            "--check",
            "--log-level",
            "warn",
        ],
    ),
];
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

pub(super) const JS_KINDS: [&str; 9] = [
    "js", "ts", "tsx", "jsx", "mjs", "cjs", "json", "jsonc", "css",
];

/// Where the project's own config picks a different tool than ariki's default.
fn styled(kind: &str, style: &Style) -> Option<&'static [Linter]> {
    if kind == "py" && style.black_not_ruff() {
        return Some(RUFF_BLACK);
    }
    (JS_KINDS.contains(&kind) && style.own_js()).then_some(OWN_JS)
}

/// The default linters for a kind of file; file arguments are appended.
fn defaults(kind: &str) -> &'static [Linter] {
    match kind {
        "py" => RUFF,
        "sh" | "bash" => SHELLCHECK,
        "go" => GOFMT,
        "rs" => RUSTFMT,
        "rb" => RUBOCOP,
        "dart" => DART,
        "workflow" => ACTIONLINT,
        "Dockerfile" => HADOLINT,
        k if JS_KINDS.contains(&k) => BIOME,
        _ => &[],
    }
}

/// The linters for a kind of file, as the project styles it.
fn linters(kind: &str, style: &Style) -> &'static [Linter] {
    styled(kind, style).unwrap_or_else(|| defaults(kind))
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

/// On the PATH, or the project's own copy (`node_modules/.bin/eslint`).
fn available(root: &Path, program: &str) -> bool {
    if program.contains('/') {
        root.join(program).is_file()
    } else {
        which(program)
    }
}

/// Files grouped by the installed linter that reads them, so each tool runs once. Tools in
/// `skip` already run elsewhere.
fn by_linter<'a>(
    root: &Path,
    files: &'a [String],
    skip: &BTreeSet<&str>,
) -> BTreeMap<Linter, Vec<&'a str>> {
    let style = Style::detect(root);
    let mut groups: BTreeMap<Linter, Vec<&str>> = BTreeMap::new();
    let existing = files.iter().filter(|f| root.join(f).is_file());
    for file in existing {
        let installed = linters(file_kind(file), &style)
            .iter()
            .filter(|(name, argv)| !skip.contains(name) && available(root, argv[0]));
        for linter in installed {
            groups.entry(*linter).or_default().push(file);
        }
    }
    groups
}

/// What a linter run said: nothing, a problem in the code, or that the tool could not start.
pub(super) enum Outcome {
    Clean,
    Problem(String),
    Unavailable(String),
}

/// A tool that cannot start is not a finding: a missing program, or a version manager's shim
/// with no version for this directory (mise, asdf).
pub(super) fn unavailable(code: i32, text: &str) -> bool {
    const SIGNS: [&str; 3] = [
        "No version is set for shim",
        "No version is set for command",
        "is not installed",
    ];
    code == 127 || SIGNS.iter().any(|s| text.contains(s))
}

fn run_linter(root: &Path, (tool, argv): Linter, files: &[&str]) -> Outcome {
    let cmd: Vec<&str> = argv.iter().chain(files).copied().collect();
    let out = run(&cmd, root, 60);
    if out.ok() {
        return Outcome::Clean;
    }
    if unavailable(out.code, &out.text) {
        let first = out.text.lines().next().unwrap_or("").to_string();
        return Outcome::Unavailable(format!("{tool} could not start, skipped: {first}"));
    }
    let detail = if out.text.is_empty() {
        format!("failed on: {}", files.join(" "))
    } else {
        out.text
    };
    Outcome::Problem(format!(
        "[{tool}] {}",
        detail.replace('\n', &format!("\n[{tool}] "))
    ))
}

/// Run the installed linters over the files that exist, one call per tool.
pub fn lint(root: &Path, files: &[String], skip: &BTreeSet<&str>) -> Findings {
    let mut res = Findings::default();
    for (linter, group) in by_linter(root, files, skip) {
        match run_linter(root, linter, &group) {
            Outcome::Clean => {}
            Outcome::Problem(problem) => res.fail(problem),
            Outcome::Unavailable(why) => res.note(why),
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
