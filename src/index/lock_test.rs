use super::*;
use crate::util::run;

fn repo() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        let mut argv = vec!["git", "-c", "user.name=t", "-c", "user.email=t@t"];
        argv.extend(args);
        assert!(run(&argv, dir.path(), 30).ok(), "{args:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(dir.path().join("a.go"), "package a\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "a"]);
    dir
}

#[test]
fn one_run_at_a_time() {
    let dir = repo();
    let held = lock(dir.path()).unwrap();
    assert!(lock(dir.path()).is_none());
    drop(held);
    let again = lock(dir.path());
    assert!(again.is_some());
    drop(again);
    let stale_at = (now() - 2.0 * STALE_SECS).to_string();
    std::fs::write(base(dir.path()).join("lock"), stale_at).unwrap();
    assert!(lock(dir.path()).is_some(), "a stale lock is taken over");
}
