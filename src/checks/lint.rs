//! Linters by language and secret scanning: only the tools that are installed run, and
//! the project's own choices win (its eslint over biome, its black over `ruff format`).

use super::Findings;
use crate::project::Style;
use crate::util::{run, which};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::tool::{Linter, run_tool};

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
const SHELLCHECK_GCC: Linter = ("shellcheck", &["shellcheck", "-f", "gcc"]);
const SHELLCHECK: &[Linter] = &[SHELLCHECK_GCC];
const SHELL_SHFMT: &[Linter] = &[SHELLCHECK_GCC, ("shfmt", &["shfmt", "-l"])];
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
    let choices = [
        (kind == "py" && style.black_not_ruff(), RUFF_BLACK),
        (["sh", "bash"].contains(&kind) && style.shfmt, SHELL_SHFMT),
        (JS_KINDS.contains(&kind) && style.own_js(), OWN_JS),
    ];
    choices.into_iter().find(|(on, _)| *on).map(|(_, l)| l)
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

/// Run the installed linters over the files that exist, one call per tool.
pub fn lint(root: &Path, files: &[String], skip: &BTreeSet<&str>) -> Findings {
    let mut res = Findings::default();
    for (linter, group) in by_linter(root, files, skip) {
        res.extend(run_tool(root, root, linter, &group));
    }
    res
}

const GITLEAKS_QUIET: [&str; 4] = ["--no-banner", "--redact", "--log-level", "warn"];

pub(crate) fn gitleaks(
    root: &Path,
    args: &[&str],
    scope: &str,
    timeout: u64,
) -> Result<(), String> {
    let cmd: Vec<&str> = ["gitleaks"]
        .iter()
        .chain(args)
        .chain(&GITLEAKS_QUIET)
        .copied()
        .collect();
    // Scanner diagnostics can contain source text even when redaction was requested.
    match run(&cmd, root, timeout).code {
        0 => Ok(()),
        1 => Err(format!(
            "[gitleaks] Possible secret in {scope}. Review locally with gitleaks --redact before sharing."
        )),
        code => Err(format!(
            "[gitleaks] Could not scan {scope} (exit {code}). Check gitleaks version and configuration, then retry."
        )),
    }
}

pub fn secrets_staged(root: &Path) -> Findings {
    let mut res = Findings::default();
    if !which("gitleaks") {
        res.note("gitleaks not installed: secrets not scanned".into());
    } else if let Err(reason) = gitleaks(
        root,
        &["git", "--pre-commit", "--staged"],
        "staged changes",
        60,
    ) {
        res.fail(reason);
    }
    res
}

pub fn secrets_files(root: &Path, files: &[String]) -> Findings {
    let mut res = Findings::default();
    if !which("gitleaks") {
        return res;
    }
    for file in files.iter().filter(|f| root.join(f).is_file()) {
        if let Err(reason) = gitleaks(root, &["dir", file], file, 60) {
            res.fail(reason);
        }
    }
    res
}

#[cfg(test)]
#[path = "lint_test.rs"]
mod tests;
