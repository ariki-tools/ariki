use super::*;

#[test]
fn an_ignored_kimun_config_changes_the_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = Config::default();
    let before = fingerprint(dir.path(), &cfg);
    assert_eq!(before, fingerprint(dir.path(), &cfg));
    std::fs::write(dir.path().join(".kimun.toml"), "[duplication]\n").unwrap();
    assert_ne!(before, fingerprint(dir.path(), &cfg));
}
