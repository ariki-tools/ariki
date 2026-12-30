//! Isolate HOME and PATH so setup can never invoke a real package manager.
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn script(dir: &Path, name: &str, body: &str) {
    let path = dir.join(name);
    fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

fn cli(dir: &Path, args: &[&str]) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ariki"));
    Command::env_clear(&mut cmd);
    Command::envs(&mut cmd, [("HOME", dir), ("PATH", dir)]);
    cmd.args(args).current_dir(dir).output().unwrap()
}

fn fixture() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("app.py"), "").unwrap();
    script(
        dir,
        "git",
        r#"case "$1" in
        --version) echo "git version 2.54.0" ;;
        rev-parse) pwd ;;
        ls-files) printf 'app.py\000' ;;
    esac"#,
    );
    script(
        dir,
        "next-km",
        r#"case "$1" in
        --version) echo "km 0.53.0" ;;
    esac"#,
    );
    temp
}

#[test]
fn first_setup_finds_languages_from_files() {
    let temp = fixture();
    let dir = temp.path();
    script(
        dir,
        "brew",
        r#"echo "$@" >> calls
    case "$2" in
        lnds/kimun/kimun) /bin/cp next-km km ;;
        *) /bin/cp next-km "$2" ;;
    esac"#,
    );
    cli(dir, &["setup"]);
    assert!(!dir.join("calls").exists());
    let run = cli(dir, &["setup", "--yes"]);
    assert!(run.status.success(), "{run:?}");
    let calls = fs::read_to_string(dir.join("calls")).unwrap();
    assert!(calls.starts_with("install lnds/kimun/kimun"));
    assert!(calls.contains("install ruff"), "{calls}");
    assert!(cli(dir, &["setup", "--yes"]).status.success());
    assert_eq!(fs::read_to_string(dir.join("calls")).unwrap(), calls);
}

#[test]
fn package_manager_success_cannot_hide_a_missing_or_broken_tool() {
    let temp = fixture();
    let dir = temp.path();
    script(dir, "brew", "exit 0");
    assert!(!cli(dir, &["setup", "--yes"]).status.success());
    script(dir, "km", "echo 'km 9.99'; exit 1");
    assert!(!cli(dir, &["setup", "--yes"]).status.success());
    let out = cli(dir, &["doctor"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("✗ km "));
}

#[test]
fn preferences_are_personal_and_opt_in() {
    let temp = fixture();
    let dir = temp.path();
    fs::write(dir.join(".ariki.toml"), "[updates]\nmode='session'").unwrap();
    let status = cli(dir, &["updates"]);
    assert!(String::from_utf8_lossy(&status.stdout).contains("off"));
    assert!(
        cli(dir, &["updates", "daily", "--tools", "kimun,ast-grep"])
            .status
            .success()
    );
    assert!(cli(dir, &["updates", "--due"]).status.success());
    assert!(!dir.join(".config/ariki/last-update").exists());
    let config = dir.join(".config/ariki/updates.toml");
    let saved = fs::read_to_string(&config).unwrap();
    assert!(saved.contains("daily") && saved.contains("ast-grep"));
    assert!(
        !cli(dir, &["updates", "daily", "--tools", "unknown"])
            .status
            .success()
    );
    assert_eq!(fs::read_to_string(config).unwrap(), saved);
    assert!(cli(dir, &["updates", "off"]).status.success());
    assert!(cli(dir, &["updates", "--due"]).status.success());
    assert!(!dir.join(".config/ariki/last-update").exists());
}

#[test]
fn incomplete_plan_fails_without_installing() {
    let temp = fixture();
    let dir = temp.path();
    std::os::unix::fs::symlink("missing", dir.join(".mise")).unwrap();
    script(dir, "brew", "echo called >> calls");
    assert!(!cli(dir, &["setup"]).status.success());
    assert!(!dir.join("calls").exists());
}
