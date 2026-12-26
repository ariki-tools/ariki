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
fn a_configured_command_or_a_repository_without_code_stays_quiet() {
    let dir = tracked(&[("main.go", "package main\n")]);
    assert_eq!(missing_tests(dir.path(), "go test ./..."), None);
    let docs = tracked(&[("README.md", "# Guide\n"), ("data.json", "{}\n")]);
    assert_eq!(missing_tests(docs.path(), ""), None);
}
