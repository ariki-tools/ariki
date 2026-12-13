use super::*;
use std::process::Command;

fn git_in(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok);
}

fn config(test: &str) -> Config {
    let mut cfg = Config::default();
    cfg.checks.secrets = false;
    cfg.checks.test = test.into();
    cfg.gate.fail_below = "F--".into();
    cfg
}

#[test]
fn runs_caches_and_refuses_dirty_trees() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("a.txt"), "a").unwrap();
    git_in(root, &["add", "."]);
    git_in(root, &["commit", "-q", "-m", "chore: a"]);
    let cfg = config("echo boom; exit 3");
    let failed = run_ci(root, &cfg, "HEAD", false).unwrap();
    assert!(!failed.ok() && !failed.cached);
    assert!(render(&failed).contains("[test]\nboom"));
    let cfg = config("true");
    assert!(run_ci(root, &cfg, "HEAD", false).unwrap().ok());
    assert!(run_ci(root, &cfg, "HEAD", false).unwrap().cached);
    assert!(!run_ci(root, &cfg, "HEAD", true).unwrap().cached);
    std::fs::write(root.join("b.txt"), "b").unwrap();
    assert!(run_ci(root, &cfg, "HEAD", false).is_err());
}
