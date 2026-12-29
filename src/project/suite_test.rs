use super::*;

#[test]
fn detects_test_commands() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(detect_test_command(dir.path()), "");
    std::fs::write(dir.path().join("go.mod"), "module x").unwrap();
    assert_eq!(detect_test_command(dir.path()), "go test ./...");
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"scripts":{"test":"vitest"}}"#,
    )
    .unwrap();
    std::fs::write(dir.path().join("bun.lock"), "").unwrap();
    assert_eq!(detect_test_command(dir.path()), "bun run test");
}

#[test]
fn a_placeholder_script_does_not_hide_a_real_suite() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("go.mod"), "module demo").unwrap();
    for script in ["  ", r#"echo "Error: no test specified" && exit 1"#] {
        let package = serde_json::json!({"scripts": {"test": script}});
        std::fs::write(root.join("package.json"), package.to_string()).unwrap();
        assert_eq!(detect_test_command(root), "go test ./...");
    }
}

fn tracked(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(&["init", "-q"], dir.path());
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    git(&["add", "."], dir.path());
    dir
}

#[test]
fn code_without_a_test_command_is_reported() {
    let dir = tracked(&[("main.go", "package main\n")]);
    let text = missing_tests(dir.path(), "").unwrap();
    assert!(text.contains("is empty. Set your test command") && !text.contains("Detected"));
    std::fs::write(dir.path().join("go.mod"), "module x").unwrap();
    let text = missing_tests(dir.path(), "  ").unwrap();
    assert!(text.contains("Detected `go test ./...`"), "{text}");
}

#[test]
fn a_shell_project_also_needs_a_test_command() {
    for name in ["run.sh", "build.bash"] {
        let dir = tracked(&[(name, "echo build")]);
        assert!(missing_tests(dir.path(), "  ").is_some(), "{name}");
    }
}

#[test]
fn a_configured_command_or_a_repository_without_code_stays_quiet() {
    let dir = tracked(&[("main.go", "package main\n")]);
    assert_eq!(missing_tests(dir.path(), "go test ./..."), None);
    let docs = tracked(&[("README.md", "# Guide\n"), ("data.json", "{}\n")]);
    assert_eq!(missing_tests(docs.path(), ""), None);
}
