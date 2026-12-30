//! What a repository already has: hook managers, style tools and its own commands.
//!
//! ariki works with them, not over them: the project's eslint beats ariki's biome, its
//! `bun run lint` beats a guessed one, and its husky or pre-commit hooks keep running.

pub mod js;
pub mod just;
pub mod mise;
mod mise_tools;
mod others;
mod suite;

pub use others::run_at_commit;
pub use suite::{detect_test_command, missing_tests};

use crate::util::git;
use crate::wiring::load_json;
use std::path::Path;

/// Style and lint tools the project has configured itself.
#[derive(Default, Debug, PartialEq)]
pub struct Style {
    pub biome: bool,
    pub eslint: bool,
    pub prettier: bool,
    pub ruff: bool,
    pub black: bool,
    pub shfmt: bool,
}

pub(crate) const BIOME: &[&str] = &["biome.json", "biome.jsonc"];
pub(crate) const ESLINT: &[&str] = &[
    "eslint.config.js",
    "eslint.config.mjs",
    "eslint.config.cjs",
    "eslint.config.ts",
    ".eslintrc",
    ".eslintrc.js",
    ".eslintrc.cjs",
    ".eslintrc.json",
    ".eslintrc.yml",
    ".eslintrc.yaml",
];
pub(crate) const PRETTIER: &[&str] = &[
    ".prettierrc",
    ".prettierrc.json",
    ".prettierrc.yml",
    ".prettierrc.yaml",
    ".prettierrc.js",
    ".prettierrc.cjs",
    ".prettierrc.mjs",
    "prettier.config.js",
    "prettier.config.cjs",
    "prettier.config.mjs",
];
pub(crate) const RUFF: &[&str] = &["ruff.toml", ".ruff.toml"];
/// EditorConfig keys only shfmt reads: a project that sets one formats shell with it.
const SHFMT_KEYS: [&str; 6] = [
    "switch_case_indent",
    "binary_next_line",
    "space_redirects",
    "keep_padding",
    "function_next_line",
    "shell_variant",
];

fn any_file(root: &Path, names: &[&str]) -> bool {
    names.iter().any(|n| root.join(n).is_file())
}

fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).unwrap_or_default()
}

/// The project's `.editorconfig` sets a key only shfmt reads.
pub fn shfmt_editorconfig(root: &Path) -> bool {
    let text = read(root, ".editorconfig");
    let keys = text.lines().filter_map(|l| l.split('=').next());
    let keys = keys.map(|k| k.trim().to_ascii_lowercase());
    keys.into_iter().any(|k| SHFMT_KEYS.contains(&k.as_str()))
}

impl Style {
    pub fn detect(root: &Path) -> Self {
        let package = load_json(&root.join("package.json"));
        let pyproject = read(root, "pyproject.toml");
        Style {
            biome: any_file(root, BIOME),
            eslint: any_file(root, ESLINT) || !package["eslintConfig"].is_null(),
            prettier: any_file(root, PRETTIER) || !package["prettier"].is_null(),
            ruff: any_file(root, RUFF) || pyproject.contains("[tool.ruff"),
            black: pyproject.contains("[tool.black"),
            shfmt: mise::pinned(root, "shfmt") || shfmt_editorconfig(root),
        }
    }

    /// The project chose eslint or prettier and not biome: ariki uses theirs.
    pub fn own_js(&self) -> bool {
        (self.eslint || self.prettier) && !self.biome
    }

    /// The project formats Python with black, not ruff.
    pub fn black_not_ruff(&self) -> bool {
        self.black && !self.ruff
    }

    /// What ariki found and will use, for `ariki init`.
    pub fn report(&self) -> Option<String> {
        let names = [
            ("biome", self.biome),
            ("eslint", self.eslint),
            ("prettier", self.prettier),
            ("ruff", self.ruff),
            ("black", self.black),
            ("shfmt", self.shfmt),
        ];
        let found: Vec<&str> = names
            .iter()
            .filter(|(_, on)| *on)
            .map(|(n, _)| *n)
            .collect();
        (!found.is_empty()).then(|| {
            format!(
                "style: your {} config is kept; ariki runs those tools with it",
                found.join(", ")
            )
        })
    }
}

/// Hook managers that already run on this repository's git hooks.
pub fn hook_managers(root: &Path) -> Vec<String> {
    let package = load_json(&root.join("package.json"));
    let checks = [
        ("husky", root.join(".husky").is_dir()),
        (
            "lefthook",
            any_file(root, &["lefthook.yml", ".lefthook.yml", "lefthook.yaml"]),
        ),
        ("pre-commit", root.join(".pre-commit-config.yaml").is_file()),
        ("simple-git-hooks", !package["simple-git-hooks"].is_null()),
        ("lint-staged", !package["lint-staged"].is_null()),
    ];
    let mut found: Vec<String> = checks
        .iter()
        .filter(|(_, on)| *on)
        .map(|(n, _)| n.to_string())
        .collect();
    let hooks_path = git(&["config", "core.hooksPath"], root);
    if !hooks_path.is_empty() && !hooks_path.contains(".husky") {
        found.push(format!("core.hooksPath={hooks_path}"));
    }
    found
}

fn has_target(text: &str, target: &str) -> bool {
    text.lines().any(|l| {
        l.strip_prefix(target)
            .is_some_and(|rest| rest.starts_with(':') || rest.starts_with(' '))
    })
}

fn node_lint(root: &Path) -> Option<String> {
    load_json(&root.join("package.json"))["scripts"]["lint"].as_str()?;
    Some(js::script(root, "lint"))
}

/// The project's own lint command, if it has one; otherwise its ecosystem's usual one.
pub fn lint_command(root: &Path) -> String {
    let own = just::recipe_command(root, "lint")
        .or_else(|| node_lint(root))
        .or_else(|| has_target(&read(root, "Makefile"), "lint").then(|| "make lint".into()));
    let usual = || {
        if root.join("Cargo.toml").is_file() {
            Some("cargo clippy --all-targets -- -D warnings".to_string())
        } else {
            root.join("go.mod").is_file().then(|| "go vet ./...".into())
        }
    };
    own.or_else(usual).unwrap_or_default()
}

/// The nearest directory, from the file's up to the root, that holds one of `names`.
pub fn nearest(root: &Path, file: &str, names: &[&str]) -> Option<std::path::PathBuf> {
    let dir = root.join(file);
    let mut dirs = dir.ancestors().skip(1).take_while(|d| d.starts_with(root));
    let holds = |d: &&Path| names.iter().any(|n| d.join(n).exists());
    dirs.find(holds).map(Path::to_path_buf)
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
