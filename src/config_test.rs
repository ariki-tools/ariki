use super::*;

#[test]
fn partial_file_keeps_the_other_defaults() {
    let cfg = parse("[gate]\nfail_below = \"A\"\n[review]\nmodels.codex = { deep = \"gpt-6\" }\n")
        .unwrap();
    assert_eq!(cfg.gate.fail_below, "A");
    assert_eq!(cfg.gate.cognitive_max, 15);
    assert!(cfg.guard.block_no_verify);
    assert_eq!(cfg.review.model("codex", true), "gpt-6");
    assert_eq!(cfg.review.model("claude", true), "opus");
}

#[test]
fn typos_are_errors() {
    let err = parse("[gate]\ncognitive_maxx = 'private_marker'\n")
        .err()
        .unwrap();
    assert!(!err.contains("private_marker"));
    assert!(err.contains("cognitive_maxx"), "{err}");
}

#[test]
fn defaults() {
    let cfg = Config::default();
    assert_eq!(cfg.review.model("claude", false), "haiku");
    assert_eq!(cfg.review.model("unknown", false), "");
    assert_eq!(cfg.commit.types.len(), 12);
}

#[test]
fn scanner_is_explicit_and_cannot_be_disabled_by_another_setting() {
    assert!(Config::default().checks.required_sast.is_none());
    for name in ["semgrep", "opengrep"] {
        let cfg = parse(&format!("[checks]\nrequired_sast = '{name}'")).unwrap();
        assert_eq!(cfg.checks.required_sast.unwrap().name(), name);
    }
    assert!(parse("[checks]\nrequired_sast = 'typo'").is_err());
    assert!(parse("[checks]\nrequired_sast = 'semgrep'\nsecurity = false").is_err());
}

#[test]
fn progressive_lint_is_explicit_and_rejects_typos() {
    assert!(parse("").unwrap().gate.progressive_lint.is_empty());
    assert!(parse("[gate]\nprogressive_lint = [\"rubocop\"]").is_ok());
    assert!(parse("[gate]\nprogressive_lint = [\"rubocp\"]").is_err());
}

#[test]
fn errors_omit_private_values_from_invalid_guard_settings() {
    for (setting, hint) in [
        ("['private_marker'", "line 2"),
        ("'private_marker'", "guard.extra_deny"),
    ] {
        let input = format!("[guard]\nextra_deny = {setting}");
        let error = parse(&input).err().unwrap();
        assert!(!error.contains("private_marker"));
        assert!(error.contains(hint), "{error}");
    }
}
