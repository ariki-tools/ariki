use super::*;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::{fs, path::PathBuf};
use std::{fs::DirBuilder, os::unix::fs::DirBuilderExt};

const GOOD: &str = "[resources.tests]\nmax_concurrent=1\nmin_idle_percent=0\nmax_wait_seconds=8\n";

fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
    let home = base.join("home");
    let cwd = base.join("project");
    for path in [&home, &cwd] {
        DirBuilder::new().mode(0o700).create(path).unwrap();
    }
    (dir, home, cwd)
}

#[test]
fn one_pool_across_projects_and_no_reset_on_loss() {
    let (_dir, home, cwd) = fixture();
    let other = cwd.join("nested");
    fs::create_dir(&other).unwrap();
    let mut queue = open_at(&home, &cwd).unwrap();
    let clock = || {
        Ok(crate::resources::Instant {
            boot: [1; 16],
            millis: 0,
        })
    };
    let one = std::num::NonZeroU32::MIN;
    let t = queue.enqueue(clock, one, one).unwrap();
    let mut second = open_at(&home, &other).unwrap();
    assert!(matches!(
        second.reserve(&t, || Ok((clock()?, one))).unwrap(),
        crate::resources::Admission::Reserved(_)
    ));
    drop(queue);
    drop(second);
    let db = home.join(ROOT).join("capacity.sqlite3");
    fs::rename(&db, home.join("saved")).unwrap();
    assert!(open_at(&home, &cwd).is_err());
    assert!(!db.exists());
}

#[test]
fn reread_user_policy_only() {
    let (_dir, home, cwd) = fixture();
    fs::write(cwd.join("resources.toml"), GOOD).unwrap();
    let p = policy_at(&home, &cwd).unwrap();
    assert_eq!(
        (p.slots.get(), p.min_idle_percent(), p.wait_ms.get()),
        (2, 35, 780000)
    );
    let config = home.join(".config/ariki/resources.toml");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(&config, GOOD).unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o600)).unwrap();
    let p = policy_at(&home, &cwd).unwrap();
    assert_eq!(
        (p.slots.get(), p.min_idle_percent(), p.wait_ms.get()),
        (1, 0, 8000)
    );
    for s in [
        format!("secret=42\n{GOOD}"),
        format!("{GOOD}\n[resources.other]"),
        String::new(),
        " ".repeat(17000) + GOOD,
    ] {
        fs::write(&config, s).unwrap();
        assert_eq!(policy_at(&home, &cwd), Err(INVALID));
    }
    fs::write(&config, GOOD).unwrap();
    fs::set_permissions(&config, fs::Permissions::from_mode(0o666)).unwrap();
    assert_eq!(policy_at(&home, &cwd), Err(INVALID));
}

#[test]
fn reject_links_and_checkout_before_initialization() {
    let (_dir, home, cwd) = fixture();
    symlink(&cwd, home.join(".config")).unwrap();
    assert!(policy_at(&home, &cwd).is_err());
    let link = cwd.join("alias");
    symlink(&home, &link).unwrap();
    assert!(open_at(&link, &cwd).is_err());
    fs::write(home.join(".git"), "worktree").unwrap();
    assert!(open_at(&home, &cwd).is_err());
    assert!(!home.join(ROOT).exists());
}

#[test]
fn reject_missing_account_home() {
    if std::env::var_os("HOME").is_none() {
        assert!(matches!(open(), Err(UNSAFE)));
        assert_eq!(policy(), Err(UNSAFE));
        return;
    }
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .env_remove("HOME")
        .args([
            "--exact",
            "resources::personal::tests::reject_missing_account_home",
        ])
        .status()
        .unwrap();
    assert!(status.success());
}

#[test]
fn simultaneous_initializers_publish_one_complete_database() {
    use std::os::unix::fs::MetadataExt;
    let (_dir, home, cwd) = fixture();
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        let join = || {
            start.wait();
            let _queue = open_at(&home, &cwd).unwrap();
            fs::metadata(home.join(ROOT).join("capacity.sqlite3"))
                .unwrap()
                .ino()
        };
        let first = scope.spawn(join);
        let second = scope.spawn(join);
        assert_eq!(first.join().unwrap(), second.join().unwrap());
    });
}
