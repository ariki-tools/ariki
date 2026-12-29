//! The project's own test command: how to guess it, and what to say when none is configured.
//! A push that ran no tests must not read like one that passed them.

use crate::util::git;
use crate::wiring::load_json;
use std::path::Path;

const TEST_COMMANDS: [(&str, &str); 8] = [
    ("Cargo.toml", "cargo test --quiet"),
    ("go.mod", "go test ./..."),
    ("pyproject.toml", "python3 -m pytest -q"),
    ("pytest.ini", "python3 -m pytest -q"),
    ("mix.exs", "mix test"),
    ("pubspec.yaml", "dart test"),
    ("bin/rails", "bin/rails test"),
    ("Gemfile", "bundle exec rake test"),
];

/// Tracked files that make a test command worth asking for. Documentation and settings do not.
const SOURCES: [&str; 24] = [
    "*.bash", "*.c", "*.cc", "*.cpp", "*.cs", "*.dart", "*.ex", "*.go", "*.java", "*.js", "*.jsx",
    "*.kt", "*.mjs", "*.php", "*.py", "*.rb", "*.rs", "*.scala", "*.sh", "*.svelte", "*.swift",
    "*.ts", "*.tsx", "*.vue",
];

fn node_test(root: &Path) -> Option<String> {
    let package = load_json(&root.join("package.json"));
    let script = package["scripts"]["test"].as_str()?.trim();
    if script.is_empty() || script == r#"echo "Error: no test specified" && exit 1"# {
        return None;
    }
    Some(super::js::script(root, "test"))
}

/// The project's test command, guessed from its manifests.
pub fn detect_test_command(root: &Path) -> String {
    let by_marker = || {
        TEST_COMMANDS
            .iter()
            .find(|(m, _)| root.join(m).is_file())
            .map(|(_, c)| c.to_string())
    };
    super::just::recipe_command(root, "test")
        .or_else(|| node_test(root))
        .or_else(by_marker)
        .unwrap_or_default()
}

fn has_code(root: &Path) -> bool {
    let mut args = vec!["ls-files", "--"];
    args.extend(SOURCES);
    !git(&args, root).is_empty()
}

/// Why no tests run before a push and what to do about it; None when a command is configured
/// or the repository has no code.
pub fn missing_tests(root: &Path, configured: &str) -> Option<String> {
    if !configured.trim().is_empty() || !has_code(root) {
        return None;
    }
    let detected = detect_test_command(root);
    let next = if detected.is_empty() {
        "Set your test command there".to_string()
    } else {
        format!("Detected `{detected}`. Review it, then set it there")
    };
    Some(format!(
        "`test` under [checks] in .ariki.toml is empty. {next}."
    ))
}

#[cfg(test)]
#[path = "suite_test.rs"]
mod tests;
