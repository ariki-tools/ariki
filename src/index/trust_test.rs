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
fn a_clone_is_trusted_by_a_run_by_hand() {
    let dir = repo();
    assert!(!trusted(dir.path()));
    trust(dir.path());
    assert!(trusted(dir.path()));
}
