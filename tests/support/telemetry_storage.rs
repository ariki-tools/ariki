//! Exercise the full command boundary, including denied commits.
use super::{Repo, stderr};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};

#[test]
fn unsafe_storage_never_changes_a_git_decision() {
    let repo = Repo::new();
    let dir = repo.data.path();
    let target = dir.join("private-marker");
    fs::write(&target, "intact").unwrap();
    let path = dir.join("ariki.db");
    if path.exists() {
        fs::rename(&path, dir.join("initial.db")).unwrap();
    }
    symlink(&target, &path).unwrap();
    let stats = repo.run(&["ariki", "stats", "--json"], None);
    assert!(!stats.status.success());
    assert!(stderr(&stats).contains("Cannot verify telemetry storage"));
    assert!(!stderr(&stats).contains("private-marker"));
    let args = ["ariki", "git", "commit-msg", "message"];
    repo.write("message", "fix: preserve decisions");
    let allowed = repo.run(&args, None);
    assert!(allowed.status.success(), "{allowed:?}");
    repo.write("message", "invalid");
    assert!(!repo.run(&args, None).status.success());
    assert_eq!(fs::read_to_string(&target).unwrap(), "intact");
}

#[test]
fn stats_upgrades_a_legacy_database_in_place() {
    let repo = Repo::new();
    let args = ["ariki", "stats", "--json"];
    assert!(repo.run(&args, None).status.success());
    let db = repo.data.path().join("ariki.db");
    fs::set_permissions(&db, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(repo.run(&args, None).status.success());
    assert_eq!(db.metadata().unwrap().permissions().mode() & 0o777, 0o600);
}
