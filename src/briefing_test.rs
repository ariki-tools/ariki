use super::*;
use std::process::Command;

#[test]
fn says_where_to_work_and_what_tasks_exist() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git_in = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap()
    };
    git_in(&["init", "-q", "-b", "main"]);
    std::fs::write(
        root.join("justfile"),
        "default:\n  just --list\ntest:\n  cargo test\n",
    )
    .unwrap();
    let cfg = Config::default();
    let text = session_context(root, &cfg);
    assert!(
        text.contains("You are on main") && text.contains("`just test`"),
        "{text}"
    );
    assert!(!text.contains("just default"));
    git_in(&["checkout", "-q", "-b", "feat/x"]);
    assert!(!session_context(root, &cfg).contains("You are on"));
}
