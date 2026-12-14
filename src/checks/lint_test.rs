use super::*;

#[test]
fn kinds() {
    assert_eq!(file_kind("src/a.py"), "py");
    assert_eq!(file_kind("docker/Dockerfile.dev"), "Dockerfile");
    assert_eq!(file_kind(".github/workflows/ci.yml"), "workflow");
    assert_eq!(file_kind("config/app.yml"), "yml");
}

#[test]
fn every_kind_has_its_linter() {
    for (kind, tool) in [
        ("py", "ruff"),
        ("tsx", "biome"),
        ("sh", "shellcheck"),
        ("rb", "rubocop"),
        ("workflow", "actionlint"),
    ] {
        assert_eq!(linters(kind, &Style::default())[0].0, tool);
    }
    assert!(linters("md", &Style::default()).is_empty());
}

#[test]
fn the_projects_style_wins() {
    let eslint = Style {
        eslint: true,
        ..Style::default()
    };
    assert_eq!(linters("ts", &eslint)[0].0, "eslint");
    let black = Style {
        black: true,
        ..Style::default()
    };
    assert_eq!(linters("py", &black)[1].0, "black");
}

#[test]
fn local_binaries_count() {
    let dir = tempfile::tempdir().unwrap();
    assert!(!available(dir.path(), "node_modules/.bin/eslint"));
    std::fs::create_dir_all(dir.path().join("node_modules/.bin")).unwrap();
    std::fs::write(dir.path().join("node_modules/.bin/eslint"), "").unwrap();
    assert!(available(dir.path(), "node_modules/.bin/eslint"));
}

#[test]
fn a_tool_that_cannot_start_is_not_a_finding() {
    let shim =
        "mise ERROR No version is set for shim: actionlint. Run `mise use -g actionlint@1.7.12`";
    assert!(unavailable(1, shim));
    assert!(unavailable(127, "actionlint: not found"));
    assert!(!unavailable(
        1,
        "ci.yml:3:5: unexpected key \"on\" [syntax-check]"
    ));
}
