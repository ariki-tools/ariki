use super::catalog::linter_for;
use super::*;

#[test]
fn linters_follow_languages() {
    assert_eq!(linter_for("Python").map(|t| t.bin), Some("ruff"));
    assert_eq!(linter_for("TypeScript").map(|t| t.bin), Some("biome"));
    assert!(linter_for("Markdown").is_none());
}

#[test]
fn required_tools_come_first() {
    let tools = wanted(None);
    assert_eq!(tools[0].bin, "git");
    assert_eq!(tools[1].bin, "km");
    assert!(tools[0].why.starts_with("required"));
}

#[test]
fn reads_git_version() {
    assert!(version("git", "--version").is_some_and(|v| v >= (2, 0)));
    assert!(version("no-such-tool-ariki", "--version").is_none());
}

fn project(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    assert!(crate::util::git_output(&["init", "-q"], dir.path(), 10).ok());
    for (name, body) in files {
        let path = dir.path().join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }
    dir
}

fn selected(dir: &tempfile::TempDir) -> Vec<&'static str> {
    targets::plan(dir.path())
        .unwrap()
        .tools
        .into_iter()
        .map(|t| t.bin)
        .collect()
}

#[test]
fn configuration_alone_does_not_require_a_language_package() {
    let dir = project(&[
        ("README.md", "notes"),
        (".codex/hooks.json", "{}"),
        ("settings.json", "{}"),
        ("docs/site.yml", "title: Sample"),
        ("nested/.github/workflows/test.yml", ""),
        (".github/workflows/nested/ci.yml", ""),
    ]);
    assert!(selected(&dir).is_empty());
    std::fs::write(dir.path().join(".github/workflows/test.yaml"), "").unwrap();
    assert_eq!(selected(&dir), ["actionlint"]);
    std::fs::write(dir.path().join("biome.json"), "{}").unwrap();
    assert_eq!(selected(&dir), ["actionlint", "biome"]);
}

#[test]
fn nested_style_and_pins_never_trigger_a_global_substitute() {
    let dir = project(&[
        ("apps/web/eslint.config.js", ""),
        ("apps/web/src/main.ts", ""),
        ("api/main.py", ""),
        ("api/mise.toml", "[tools]\nruff = '0.9.1'"),
    ]);
    assert!(selected(&dir).is_empty());
    std::fs::create_dir(dir.path().join("apps/web2")).unwrap();
    std::fs::write(dir.path().join("apps/web2/main.ts"), "").unwrap();
    std::fs::remove_file(dir.path().join("api/mise.toml")).unwrap();
    assert_eq!(selected(&dir), ["biome", "ruff"]);
}

#[test]
fn disabled_actions_and_duplicate_packages() {
    let dir = project(&[
        ("a.py", ""),
        ("b.py", ""),
        ("test.rb", ""),
        (".ariki.toml", "[checks]\nlinters=false"),
    ]);
    assert_eq!(selected(&dir), ["ruff"]);
    std::fs::write(
        dir.path().join(".ariki.toml"),
        "[checks]\nlinters=false\n[hooks]\nformat=false",
    )
    .unwrap();
    assert!(selected(&dir).is_empty());
}

#[test]
fn inventory_ignores_deleted_ignored_linked_and_dependency_files() {
    let dir = project(&[
        ("vendor/a.rb", ""),
        ("node_modules/a.js", ""),
        ("target/a.sh", ""),
        (".venv/main.py", ""),
        ("lost.py", ""),
        (".gitignore", "ignored/\n"),
        ("ignored/main.ts", ""),
    ]);
    assert!(crate::util::git_output(&["add", "lost.py"], dir.path(), 10).ok());
    std::fs::remove_file(dir.path().join("lost.py")).unwrap();
    std::os::unix::fs::symlink("vendor/a.rb", dir.path().join("link.rb")).unwrap();
    assert!(selected(&dir).is_empty());
}

#[test]
fn invalid_manifests_do_not_create_backups_or_choose_a_default() {
    let dir = project(&[("main.ts", ""), ("package.json", "{")]);
    assert!(targets::plan(dir.path()).unwrap().incomplete);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
}

#[test]
fn ambiguous_scopes_never_choose_an_alternative_provider() {
    let dir = project(&[
        ("web/main.ts", ""),
        ("api/start.py", ""),
        ("bin/mise", ""),
        ("bin/go.sh", ""),
    ]);
    std::os::unix::fs::symlink("missing", dir.path().join("web/eslint.config.js")).unwrap();
    assert_eq!(selected(&dir), ["ruff", "shellcheck"]);
    assert!(language_summary(dir.path()).contains("incomplete"));
    assert!(!catalog::recommended(Some(dir.path())).1);
}

#[test]
fn additional_mise_locations_and_backend_options_preserve_project_ownership() {
    for file in [
        ".config/mise.toml",
        ".config/mise/config.toml",
        ".mise/config.toml",
        "mise.local.toml",
    ] {
        let dir = project(&[
            ("main.py", ""),
            (file, "[tools]\n'ubi:owner/ruff[exe=ruff]' = '1'"),
        ]);
        assert!(selected(&dir).is_empty(), "{file}");
    }
}

#[test]
fn tool_versions_backend_names_preserve_pins() {
    let dir = project(&[("app.ts", ""), (".tool-versions", "npm:@biomejs/biome 2.0")]);
    assert!(selected(&dir).is_empty());
}

#[test]
fn partial_setup_identifies_scopes_and_preserves_the_known_tools() {
    let dir = project(&[
        ("fixtures/package.json", "{"),
        ("api/main.py", ""),
        ("web/main.ts", ""),
        ("web/eslint.config.js", ""),
    ]);
    let summary = language_summary(dir.path());
    assert!(!summary.contains("incomplete"));
    assert!(summary.contains("web") && summary.contains("biome") && summary.contains("root lint"));
    std::fs::write(dir.path().join("fixtures/main.js"), "").unwrap();
    let summary = language_summary(dir.path());
    assert!(
        summary.contains("incomplete") && summary.contains("fixtures") && summary.contains("ruff")
    );
}

#[test]
fn only_nested_ownership_gets_one_warning_per_provider() {
    let dir = project(&[
        ("eslint.config.js", ""),
        ("app.ts", ""),
        ("src/app.ts", ""),
        ("web/eslint.config.js", ""),
        ("web/src/main.js", ""),
        ("web/lib/other.js", ""),
    ]);
    let notes = targets::plan(dir.path()).unwrap().notes;
    assert_eq!(notes.len(), 1);
    assert!(notes[0].contains("\"web\""));
}

#[test]
fn invalid_utf8_inventory_cannot_look_empty() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let dir = project(&[("app.py", "")]);
    // Seed the index directly because some filesystems reject non-UTF-8 filenames.
    let cwd = dir.path();
    let object = std::process::Command::new("git")
        .args(["hash-object", "-w", "--stdin"])
        .current_dir(cwd)
        .output()
        .unwrap();
    assert!(object.status.success());
    let hash = String::from_utf8(object.stdout).unwrap();
    let status = std::process::Command::new("git")
        .args([
            "update-index",
            "--add",
            "--cacheinfo",
            "100644",
            hash.trim(),
        ])
        .arg(OsStr::from_bytes(b"bad\xff.py"))
        .current_dir(cwd)
        .status()
        .unwrap();
    assert!(status.success());
    assert!(targets::plan(dir.path()).is_err());
    assert!(language_summary(dir.path()).contains("incomplete"));
}

#[test]
fn shared_invalid_settings_keep_diagnostics_bounded() {
    let dir = project(&[("apps/mise.toml", "["), ("valid/start.py", "")]);
    for index in 0..50 {
        let path = dir.path().join(format!("apps/pkg{index:02}"));
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join("main.py"), "").unwrap();
    }
    let text = language_summary(dir.path());
    assert!(text.contains("incomplete") && text.contains("ruff"));
    assert!(text.contains("pkg00") && text.contains("45 more notices"));
    assert_eq!(text.lines().count(), 8);
}
