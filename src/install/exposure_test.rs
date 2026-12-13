use super::*;
use std::process::Command;

#[test]
fn finds_includes_a_branch_can_change() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let git_in = |args: &[&str]| {
        Command::new("git")
            .args(args)
            .current_dir(&root)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .output()
            .unwrap();
    };
    git_in(&["init", "-q"]);
    assert!(versioned_includes(&root).is_empty());
    git_in(&["config", "--add", "include.path", "../tools/team.gitconfig"]);
    git_in(&["config", "--add", "include.path", "local-only.gitconfig"]);
    git_in(&[
        "config",
        "--add",
        "include.path",
        "/etc/elsewhere.gitconfig",
    ]);
    let found = versioned_includes(&root);
    assert_eq!(
        found,
        [(
            "include.path".to_string(),
            "../tools/team.gitconfig".to_string()
        )]
    );
}
