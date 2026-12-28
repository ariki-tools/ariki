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

#[test]
fn model_order_is_stable_and_a_changed_selection_invalidates_the_pass() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = Config::default();
    let models = |fast: &str| crate::config::Models {
        fast: fast.into(),
        ..Default::default()
    };
    cfg.review.models.insert("a".into(), models("first"));
    cfg.review.models.insert("b".into(), models("second"));
    let before = fingerprint(dir.path(), &cfg);
    let mut cfg = Config::default();
    cfg.review.models.insert("b".into(), models("second"));
    cfg.review.models.insert("a".into(), models("first"));
    assert_eq!(before, fingerprint(dir.path(), &cfg));
    cfg.review.models.insert("a".into(), models("changed"));
    assert_ne!(before, fingerprint(dir.path(), &cfg));
}
