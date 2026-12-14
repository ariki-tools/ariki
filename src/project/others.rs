//! What the project's other hook managers already run at commit time, so ariki's stage gate
//! does not run the same linter twice. Read from pre-commit, lefthook, husky, lint-staged,
//! simple-git-hooks and a custom `core.hooksPath`; the agent tiers still run every linter.

use crate::util::git;
use crate::wiring::load_json;
use std::collections::BTreeSet;
use std::path::Path;

/// ariki's tool names, and how other configs spell them.
const KNOWN: [(&str, &[&str]); 20] = [
    ("ruff", &["ruff"]),
    ("ruff format", &["ruff"]),
    ("black", &["black"]),
    ("biome", &["biome"]),
    ("eslint", &["eslint"]),
    ("prettier", &["prettier"]),
    ("shellcheck", &["shellcheck"]),
    ("rubocop", &["rubocop"]),
    ("hadolint", &["hadolint"]),
    ("actionlint", &["actionlint"]),
    ("gofmt", &["gofmt", "go-fmt", "gofumpt", "golangci-lint"]),
    ("rustfmt", &["rustfmt", "cargo fmt"]),
    ("dart", &["dart format"]),
    ("gitleaks", &["gitleaks"]),
    ("golangci-lint", &["golangci-lint"]),
    ("squawk", &["squawk"]),
    ("zizmor", &["zizmor"]),
    ("typos", &["typos"]),
    ("shfmt", &["shfmt"]),
    ("buf", &["buf lint", "buf-lint"]),
];

const LINT_STAGED: [&str; 9] = [
    ".lintstagedrc",
    ".lintstagedrc.json",
    ".lintstagedrc.yaml",
    ".lintstagedrc.yml",
    ".lintstagedrc.js",
    ".lintstagedrc.mjs",
    ".lintstagedrc.cjs",
    "lint-staged.config.js",
    "lint-staged.config.mjs",
];
const LEFTHOOK: [&str; 4] = [
    "lefthook.yml",
    ".lefthook.yml",
    "lefthook.yaml",
    "lefthook-local.yml",
];

fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).unwrap_or_default()
}

/// `word` in `text`, not as part of a longer name (`black` is not `blacklist`).
pub(super) fn mentions(text: &str, word: &str) -> bool {
    let alnum = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
    text.match_indices(word).any(|(i, _)| {
        let before = text[..i].chars().next_back();
        let after = text[i + word.len()..].chars().next();
        !alnum(before) && !alnum(after)
    })
}

/// A top-level YAML section: `pre-commit:` up to the next unindented key.
pub(super) fn yaml_section(text: &str, key: &str) -> String {
    let mut lines = text
        .lines()
        .skip_while(|l| !l.starts_with(&format!("{key}:")));
    let head = lines.next().unwrap_or_default();
    let body = lines.take_while(|l| l.is_empty() || l.starts_with([' ', '\t', '#']));
    std::iter::once(head)
        .chain(body)
        .collect::<Vec<_>>()
        .join("\n")
}

fn without_comments(text: &str) -> String {
    let lines = text.lines().filter(|l| !l.trim_start().starts_with('#'));
    lines.collect::<Vec<_>>().join("\n")
}

/// Everything that runs before a commit besides ariki, as text.
fn commit_time_config(root: &Path) -> String {
    let package = load_json(&root.join("package.json"));
    let lefthook = LEFTHOOK.map(|f| yaml_section(&read(root, f), "pre-commit"));
    let hooks_path = git(&["config", "core.hooksPath"], root);
    let mut parts = vec![
        read(root, ".pre-commit-config.yaml"),
        read(root, ".husky/pre-commit"),
        package["lint-staged"].to_string(),
        package["simple-git-hooks"]["pre-commit"].to_string(),
    ];
    parts.extend(LINT_STAGED.map(|f| read(root, f)));
    parts.extend(lefthook);
    if !hooks_path.is_empty() {
        parts.push(read(root, &format!("{hooks_path}/pre-commit")));
    }
    without_comments(&parts.join("\n"))
}

/// Tools another hook manager already runs at commit time.
pub fn run_at_commit(root: &Path) -> BTreeSet<&'static str> {
    let text = commit_time_config(root);
    KNOWN
        .iter()
        .filter(|(_, spellings)| spellings.iter().any(|s| mentions(&text, s)))
        .map(|(name, _)| *name)
        .collect()
}

#[cfg(test)]
#[path = "others_test.rs"]
mod tests;
