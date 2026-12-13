//! just as the project's task runner: ariki calls `just test`, `just lint`, `just fmt`, so
//! each project decides what they mean (`bin/rails test`, `cargo test`, `npm test`…).
//! `ariki init` writes a justfile when there is none; an existing one is only read.

use crate::wiring::load_json;
use std::path::Path;

pub const FILES: [&str; 2] = ["justfile", "Justfile"];

/// The justfile's text, if the project has one.
pub fn justfile(root: &Path) -> Option<String> {
    FILES
        .iter()
        .find_map(|f| std::fs::read_to_string(root.join(f)).ok())
}

/// After the name: `:` (not `:=`), or parameters and then `:`.
fn starts_recipe(rest: &str) -> bool {
    match rest.chars().next() {
        Some(':') => !rest.starts_with(":="),
        Some(' ') => rest.contains(':') && !rest.contains(":="),
        _ => false,
    }
}

fn recipe_name(line: &str) -> Option<String> {
    let line = line.strip_prefix('@').unwrap_or(line);
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let end = line.find(|c: char| !is_name(c)).unwrap_or(line.len());
    (end > 0 && starts_recipe(&line[end..])).then(|| line[..end].to_string())
}

/// Recipe names: lines like `test:` or `build target='x': deps`, not `x := 1`.
pub fn recipes(text: &str) -> Vec<String> {
    let top = text
        .lines()
        .filter(|l| !l.starts_with([' ', '\t', '#', '[']));
    top.filter_map(recipe_name).collect()
}

/// `just <recipe>` when the project's justfile has it.
pub fn recipe_command(root: &Path, recipe: &str) -> Option<String> {
    let text = justfile(root)?;
    recipes(&text)
        .iter()
        .any(|r| r == recipe)
        .then(|| format!("just {recipe}"))
}

/// (recipe, command) for the ecosystem of the repository.
type Tasks = Vec<(&'static str, String)>;

fn rails(root: &Path) -> Option<Tasks> {
    root.join("bin/rails").is_file().then(|| {
        let lint = if root.join("bin/rubocop").is_file() {
            "bin/rubocop"
        } else {
            "bundle exec rubocop"
        };
        vec![
            ("test", "bin/rails test".into()),
            ("lint", lint.into()),
            ("fmt", format!("{lint} -a")),
            ("dev", "bin/dev".into()),
        ]
    })
}

fn rust(root: &Path) -> Option<Tasks> {
    root.join("Cargo.toml").is_file().then(|| {
        vec![
            ("test", "cargo test --quiet".into()),
            ("lint", "cargo clippy --all-targets -- -D warnings".into()),
            ("fmt", "cargo fmt".into()),
            ("build", "cargo build --release".into()),
        ]
    })
}

fn node(root: &Path) -> Option<Tasks> {
    let scripts = load_json(&root.join("package.json"))["scripts"].clone();
    let scripts = scripts.as_object()?;
    let bun = root.join("bun.lock").exists() || root.join("bun.lockb").exists();
    let runner = if bun { "bun run" } else { "npm run" };
    let tasks = [
        ("test", "test"),
        ("lint", "lint"),
        ("fmt", "format"),
        ("dev", "dev"),
        ("build", "build"),
    ];
    let found = tasks
        .iter()
        .filter(|(_, script)| scripts.contains_key(*script))
        .map(|(recipe, script)| (*recipe, format!("{runner} {script}")));
    Some(found.collect())
}

fn python(root: &Path) -> Option<Tasks> {
    root.join("pyproject.toml").is_file().then(|| {
        let run = if root.join("uv.lock").is_file() {
            "uv run "
        } else {
            ""
        };
        vec![
            ("test", format!("{run}python -m pytest -q")),
            ("lint", format!("{run}ruff check .")),
            ("fmt", format!("{run}ruff format .")),
        ]
    })
}

fn go(root: &Path) -> Option<Tasks> {
    root.join("go.mod").is_file().then(|| {
        vec![
            ("test", "go test ./...".into()),
            ("lint", "go vet ./...".into()),
            ("fmt", "gofmt -w .".into()),
            ("build", "go build ./...".into()),
        ]
    })
}

fn elixir(root: &Path) -> Option<Tasks> {
    root.join("mix.exs").is_file().then(|| {
        vec![
            ("test", "mix test".into()),
            ("lint", "mix format --check-formatted".into()),
            ("fmt", "mix format".into()),
        ]
    })
}

/// What `test`, `lint`, `fmt`… mean in this repository, from its manifests.
pub fn detect(root: &Path) -> Tasks {
    let found = [rails, rust, node, python, go, elixir]
        .iter()
        .find_map(|f| f(root).filter(|t| !t.is_empty()));
    found.unwrap_or_default()
}

/// A justfile for a repository that has none.
pub fn generate(root: &Path) -> String {
    let mut out = String::from(
        "# Project tasks, run with `just <task>`. ariki calls `just lint` and `just test` before a\n\
         # push and `ariki ci` for the whole local CI. Edit freely: ariki only reads this file.\n\n\
         default:\n    @just --list\n",
    );
    for (recipe, command) in detect(root) {
        out.push_str(&format!("\n{recipe}:\n    {command}\n"));
    }
    out.push_str(
        "\n# the local CI: push gates, lint and tests in parallel on HEAD\nci:\n    ariki ci\n",
    );
    out
}

#[cfg(test)]
#[path = "just_test.rs"]
mod tests;
