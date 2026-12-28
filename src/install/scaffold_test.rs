use super::*;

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
