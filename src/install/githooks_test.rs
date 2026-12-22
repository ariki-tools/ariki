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

#[test]
fn classic_install_preserves_existing_files_and_links() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    // Use the private directory explicitly even when the developer has a global manager.
    git_in(root, &["config", "core.hooksPath", ".git/hooks"]);
    let hooks = root.join(".git/hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let original = b"# ariki is one of several checks\n";
    std::fs::write(hooks.join("pre-commit"), original).unwrap();
    let target = root.join("personal");
    std::fs::write(&target, [0xff]).unwrap();
    symlink(&target, hooks.join("post-commit")).unwrap();
    classic::install(root, &mut Vec::new()).unwrap();
    assert_eq!(std::fs::read(&target).unwrap(), [0xff]);
    assert!(hooks.join("post-commit").is_symlink());
    assert_eq!(std::fs::read(hooks.join("pre-commit")).unwrap(), original);
    assert!(hooks.join("pre-push").is_file());
}

#[test]
fn classic_install_never_writes_to_shared_hook_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    git_in(root, &["config", "core.hooksPath", "shared"]);
    assert!(classic::install(root, &mut Vec::new()).is_err());
    assert!(!root.join("shared").exists());
}

#[test]
fn named_write_failure_is_not_reported_as_success() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    std::fs::write(root.join(".git/config.lock"), "locked").unwrap();
    assert!(named::install(root).is_err());
    assert!(!installed(root));
}

#[test]
fn migration_leaves_linked_directories_untouched() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    let outside = tempfile::tempdir().unwrap();
    let file = outside.path().join("git-hook");
    std::fs::write(&file, LEGACY_MARK).unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join(".ariki")).unwrap();
    migrate(root, &mut Vec::new()).unwrap();
    assert!(file.exists());
}

#[test]
fn named_fields_reject_incomplete_entries_and_accept_git_booleans() {
    let data = "hook.ariki-stage.command\0";
    assert!(named::conflict(data));
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    git_in(dir, &["init", "-q"]);
    named::install(dir).unwrap();
    git_in(dir, &["config", "hook.ariki-stage.enabled", "yes"]);
    assert!(installed(dir));
    git_in(
        dir,
        &["config", "--add", "hook.ariki-stage.event", "pre-commit"],
    );
    assert!(!installed(dir));
}

#[test]
fn review_preserves_trailing_spaces_and_checks_linked_directories() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    git_in(root, &["config", "core.hooksPath", "hooks "]);
    let dir = super::super::hook_review::directory(root).unwrap();
    assert_eq!(dir.path.file_name().unwrap(), "hooks ");
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), root.join("hooks ")).unwrap();
    assert!(
        super::super::hook_review::inspect(root)
            .unwrap()
            .require_reviewed()
            .is_err()
    );
}

#[test]
fn directory_link_is_never_a_classic_install_target() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git_in(root, &["init", "-q"]);
    let outside = tempfile::tempdir().unwrap();
    let hooks = root.join(".git/hooks");
    if hooks.exists() {
        std::fs::rename(&hooks, root.join(".git/samples")).unwrap();
    }
    std::os::unix::fs::symlink(outside.path(), &hooks).unwrap();
    for path in [".git/hooks/", ".git/hooks/.", ".git/hooks//./"] {
        git_in(root, &["config", "core.hooksPath", path]);
        assert!(
            super::super::hook_review::inspect(root)
                .unwrap()
                .require_reviewed()
                .is_err()
        );
        assert!(classic::install(root, &mut Vec::new()).is_err());
        assert_eq!(std::fs::read_dir(outside.path()).unwrap().count(), 0);
    }
}
