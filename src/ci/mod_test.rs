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

#[test]
fn a_cached_pass_cannot_replace_a_required_scan() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: start"]);
    let mut cfg = config("true");
    let tree = git(&["rev-parse", "HEAD^{tree}"], root);
    cache::save(&cache::path(root, &tree, "HEAD"), &[]);
    assert!(run_ci(root, &cfg, "HEAD", false).unwrap().cached);
    cfg.checks.required_sast = Some(crate::config::Scanner::Semgrep);
    let report = run_ci(root, &cfg, "HEAD", false).unwrap();
    assert!(!report.cached && !report.ok());
    assert!(render(&report).contains("needs project rules"));
}

#[test]
fn progressive_lint_cannot_reuse_an_earlier_tool_result() {
    let cfg = crate::config::parse("[gate]\nprogressive_lint = [\"rubocop\"]").unwrap();
    assert!(!cache::reusable(&cfg));
}
