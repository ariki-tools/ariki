use super::*;
use crate::index::store::touch;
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
fn only_the_newest_states_are_kept_and_the_one_in_use() {
    let dir = repo();
    for s in ["s1", "s2", "s3", "s4"] {
        touch(dir.path(), s);
        std::fs::write(base(dir.path()).join(s).join("x.scip"), "").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    touch(dir.path(), "s1");
    prune(dir.path(), "s1");
    let mut left: Vec<String> = std::fs::read_dir(base(dir.path()))
        .unwrap()
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left, ["s1", "s3", "s4"]);
}

#[test]
fn a_state_without_an_index_is_dropped() {
    let dir = repo();
    touch(dir.path(), "failed");
    prune(dir.path(), "failed");
    assert!(!base(dir.path()).join("failed").exists());
}
