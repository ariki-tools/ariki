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

fn head_tree(root: &Path) -> String {
    let out = run(&["git", "rev-parse", "HEAD^{tree}"], root, 30);
    out.text.trim().to_string()
}

#[test]
fn the_state_is_the_code_on_disk_untracked_files_included() {
    let dir = repo();
    let root = dir.path();
    let clean = state(root).unwrap();
    assert_eq!(clean, head_tree(root));
    std::fs::write(root.join("b.go"), "package a\n").unwrap();
    let untracked = state(root).unwrap();
    assert_ne!(untracked, clean);
    std::fs::write(root.join("a.go"), "package a\n\nfunc F() {}\n").unwrap();
    assert_ne!(state(root).unwrap(), untracked);
    let staged = run(&["git", "diff", "--cached", "--name-only"], root, 30);
    assert!(staged.text.trim().is_empty(), "the stage is not touched");
}

#[test]
fn reading_the_state_writes_nothing_into_git() {
    let dir = repo();
    let root = dir.path();
    std::fs::write(root.join("big.bin"), vec![7u8; 4096]).unwrap();
    let objects = || run(&["git", "count-objects"], root, 30).text;
    let before = objects();
    assert!(state(root).is_some());
    assert_eq!(objects(), before);
}
