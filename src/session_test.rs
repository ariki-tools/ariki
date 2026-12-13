use super::*;
use std::process::Command;

#[test]
fn only_what_the_session_changed() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git_in = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap();
    };
    git_in(&["init", "-q"]);
    std::fs::write(root.join("a.txt"), "a").unwrap();
    git_in(&["add", "."]);
    git_in(&["commit", "-qm", "init"]);
    // someone else's uncommitted work exists before the session starts
    std::fs::write(root.join("theirs.go"), "x").unwrap();
    std::fs::write(root.join("a.txt"), "a2").unwrap();
    assert_eq!(changed_since_start(root, "s1"), None);
    record_baseline(root, "s1");
    assert_eq!(changed_since_start(root, "s1"), Some(vec![]));
    // the session edits one of them and adds a file
    std::fs::write(root.join("a.txt"), "a3").unwrap();
    std::fs::write(root.join("mine.rs"), "y").unwrap();
    let mut mine = changed_since_start(root, "s1").unwrap();
    mine.sort();
    assert_eq!(mine, ["a.txt", "mine.rs"]);
    assert_eq!(path(root, "../.."), None);
}
