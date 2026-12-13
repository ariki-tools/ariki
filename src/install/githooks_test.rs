use super::*;
use std::process::Command;

fn git_in(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn reads_git_version() {
    assert!(git_version() >= (2, 0));
}

#[test]
fn the_hook_runs_no_file_from_the_working_tree() {
    let cmd = command("commit-msg");
    assert!(cmd.contains("exec ariki git commit-msg \"$@\""));
    assert!(!cmd.contains(".ariki/"));
}

#[test]
fn hooks_live_in_git_config_and_the_old_include_goes() {
    if git_version() < (2, 54) {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q"]);
    std::fs::create_dir(root.join(".ariki")).unwrap();
    for file in LEGACY_FILES {
        std::fs::write(root.join(file), format!("# {LEGACY_MARK}\n")).unwrap();
    }
    git_in(
        root,
        &["config", "--local", "--add", "include.path", LEGACY_INCLUDE],
    );
    git_in(
        root,
        &[
            "config",
            "--local",
            "--add",
            "include.path",
            "../mine.gitconfig",
        ],
    );
    let mut log = vec![];
    install(root, &mut log).unwrap();
    let includes = git_in(root, &["config", "--local", "--get-all", "include.path"]);
    assert_eq!(
        includes, "../mine.gitconfig",
        "the user's own include stays"
    );
    assert!(!root.join(".ariki").exists());
    assert!(installed(root));
    let event = git_in(
        root,
        &["config", "--local", "--get", "hook.ariki-push.event"],
    );
    assert_eq!(event, "pre-push");
    install(root, &mut log).unwrap();
    let commands = git_in(
        root,
        &["config", "--local", "--get-all", "hook.ariki-stage.command"],
    );
    assert_eq!(commands.lines().count(), 1, "idempotent");
}
