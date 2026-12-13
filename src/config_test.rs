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
    let err = parse("[gate]\ncognitive_maxx = 10\n").err().unwrap();
    assert!(err.contains("cognitive_maxx"), "{err}");
}

#[test]
fn defaults() {
    let cfg = Config::default();
    assert_eq!(cfg.review.model("claude", false), "haiku");
    assert_eq!(cfg.review.model("unknown", false), "");
    assert_eq!(cfg.commit.types.len(), 12);
}
