use super::*;

fn ok(text: &str, cfg: &Config) -> bool {
    commit_msg(text, cfg).ok()
}

#[test]
fn conventional_commits() {
    let cfg = Config::default();
    assert!(ok("feat(auth): add tokens\n\nbody", &cfg));
    assert!(ok("# comment\nfix!: breaking", &cfg));
    assert!(ok("Merge branch 'x'", &cfg));
    assert!(!ok("changed stuff", &cfg));
    assert!(!ok(&format!("feat: {}", "x".repeat(100)), &cfg));
}

#[test]
fn dco_signoff() {
    let mut cfg = Config::default();
    cfg.commit.signoff = true;
    assert!(!ok("feat: x", &cfg));
    assert!(ok("feat: x\n\nSigned-off-by: A <a@example.com>", &cfg));
}
