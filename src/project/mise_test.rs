use super::*;

#[test]
fn a_tool_the_project_does_not_pin_runs_directly() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        command(dir.path(), "typos", &["typos", "a.rs"]),
        ["typos", "a.rs"]
    );
}

#[test]
fn reads_the_pinned_version_of_a_tool() {
    let dir = tempfile::tempdir().unwrap();
    let text = "[tools]\n\"aqua:aquasecurity/trivy\" = \"0.77.0\"\ngo = \"1.27\"\n";
    std::fs::write(dir.path().join("mise.toml"), text).unwrap();
    if which("mise") {
        assert_eq!(version(dir.path(), "trivy").as_deref(), Some("0.77.0"));
        assert_eq!(version(dir.path(), "go").as_deref(), Some("1.27"));
    }
    assert!(version(dir.path(), "ruff").is_none());
}
