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
fn context_never_overwrites() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("CLAUDE.md"), "mine").unwrap();
    let mut log = vec![];
    context(dir.path(), &mut log).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.path().join("CLAUDE.md")).unwrap(),
        "mine"
    );
    assert!(!dir.path().join("AGENTS.md").exists());
}
