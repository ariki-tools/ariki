use super::*;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::fs::symlink;
use tempfile::tempdir;

fn mode(path: &Path) -> u32 {
    path.metadata().unwrap().mode() & 0o7777
}

fn chmod(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

#[test]
fn first_write_creates_private_storage_and_read_does_not_create() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path().join("new/data");
    assert!(open(&dir, false).is_err());
    assert!(!dir.exists());
    let db = open(&dir, true).unwrap();
    db.execute_batch(super::super::SCHEMA).unwrap();
    assert_eq!(mode(&dir), 0o700);
    assert_eq!(mode(&dir.join(DATABASE)), 0o600);
    db.execute_batch("BEGIN; INSERT INTO events(ts) VALUES(1)")
        .unwrap();
    assert_eq!(mode(&dir.join("ariki.db-journal")), 0o600);
    db.execute_batch("ROLLBACK").unwrap();
    assert!(
        open(&dir, false)
            .unwrap()
            .is_readonly(rusqlite::MAIN_DB)
            .unwrap()
    );
}

#[test]
fn upgrades_only_recognized_history_without_replacing_it() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let file = dir.join(DATABASE);
    let db = Connection::open(&file).unwrap();
    db.execute_batch(super::super::SCHEMA).unwrap();
    db.execute("INSERT INTO events(ts) VALUES(42)", []).unwrap();
    drop(db);
    let inode = file.metadata().unwrap().ino();
    for old in [0o644, 0o640, 0o604] {
        chmod(&file, old);
        assert!(open(dir, false).is_err());
        assert_eq!(mode(&file), old);
        let db = open(dir, true).unwrap();
        assert_eq!(mode(&file), 0o600);
        assert_eq!(file.metadata().unwrap().ino(), inode);
        let ts: f64 = db
            .query_row("SELECT ts FROM events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(ts, 42.0);
    }
}

#[test]
fn unrelated_databases_and_unsafe_modes_are_left_alone() {
    let tmp = tempdir().unwrap();
    let file = tmp.path().join(DATABASE);
    Connection::open(&file)
        .unwrap()
        .execute_batch("CREATE TABLE events(id); CREATE TABLE sessions(id);")
        .unwrap();
    for old in [0o644, 0o666, 0o400] {
        chmod(&file, old);
        assert!(open(tmp.path(), true).is_err());
        assert_eq!(mode(&file), old);
    }
}

#[test]
fn refuses_linked_databases_and_auxiliaries_before_mutating_anything() {
    let tmp = tempdir().unwrap();
    let source = tmp.path().join("other");
    fs::write(&source, "untouched").unwrap();
    chmod(&source, 0o644);
    for name in [DATABASE, "ariki.db-journal", "ariki.db-wal", "ariki.db-shm"] {
        let dir = tempdir().unwrap();
        let path = dir.path().join(name);
        symlink(&source, &path).unwrap();
        assert!(open(dir.path(), true).is_err());
        assert!(open(dir.path(), false).is_err());
        fs::remove_file(&path).unwrap();
        fs::hard_link(&source, &path).unwrap();
        assert!(open(dir.path(), true).is_err());
        assert_eq!(mode(&source), 0o644);
        assert_eq!(fs::read(&source).unwrap(), b"untouched");
    }
}

#[test]
fn rejects_relative_linked_shared_and_checkout_directories() {
    let tmp = tempdir().unwrap();
    let dir = tmp.path();
    let link = dir.join("alias");
    symlink(dir, &link).unwrap();
    assert!(open(Path::new("relative"), true).is_err());
    assert!(open(&dir.join("../other"), true).is_err());
    assert!(open(&link.join("child"), true).is_err());
    chmod(dir, 0o777);
    assert!(open(dir, true).is_err());
    chmod(dir, 0o700);
    fs::write(dir.join(".git"), "gitdir: placeholder").unwrap();
    assert!(open(&dir.join("child"), true).is_err());
    assert!(!dir.join("child").exists());
    assert!(!dir.join(DATABASE).exists());
}

#[test]
fn first_writers_share_one_private_file() {
    let tmp = tempdir().unwrap();
    let root = tmp.path().join("new");
    let barrier = std::sync::Barrier::new(2);
    let writer = || {
        barrier.wait();
        let db = open(&root, true).unwrap();
        let file = root.join(DATABASE);
        assert_eq!(mode(&file), 0o600);
        let inode = file.metadata().unwrap().ino();
        drop(db);
        inode
    };
    std::thread::scope(|scope| {
        let first = scope.spawn(writer);
        assert_eq!(writer(), first.join().unwrap());
    });
}
