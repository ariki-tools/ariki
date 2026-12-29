use super::*;
use crate::resources::{Admission, Instant};
use std::num::NonZeroU32;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

const LOCK: Duration = Duration::from_secs(2);

fn mode(path: &Path, bits: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(bits)).unwrap();
}

fn fixture() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    mode(&base, 0o700);
    let root = base.join("private-marker");
    let project = base.join("project");
    fs::create_dir(&root).unwrap();
    mode(&root, 0o700);
    fs::create_dir(&project).unwrap();
    let store = Store::new(&root, &project).unwrap();
    (dir, store)
}

fn now() -> rusqlite::Result<Instant> {
    Ok(Instant {
        boot: [1; 16],
        millis: 0,
    })
}

#[test]
fn worktrees_share_one_slot_and_cannot_reinitialize_it() {
    let (_dir, store) = fixture();
    store.initialize().unwrap();
    let second = store.checkout.with_file_name("second");
    fs::create_dir(&second).unwrap();
    let other = Store::new(&store.root, &second).unwrap();
    let mut a = store.open(LOCK).unwrap();
    let mut b = other.open(LOCK).unwrap();
    let one = NonZeroU32::MIN;
    let first = a.enqueue(now, one, one).unwrap();
    let next = b.enqueue(now, one, one).unwrap();
    let read = || Ok((now()?, one));
    let Admission::Reserved(slot) = a.reserve(&first, read).unwrap() else {
        panic!()
    };
    assert_eq!(other.initialize(), Err(Error::Occupied));
    assert!(matches!(
        b.reserve(&next, read).unwrap(),
        Admission::Waiting(_)
    ));
    assert!(a.release(&slot).unwrap());
    assert!(matches!(
        b.reserve(&next, read).unwrap(),
        Admission::Reserved(_)
    ));
    let meta = store.root.join(DATABASE).symlink_metadata().unwrap();
    assert_eq!(meta.mode() & 0o777, 0o600);
    assert_eq!(meta.nlink(), 1);
}

#[test]
fn concurrent_initialization_publishes_one_database() {
    let (_dir, store) = fixture();
    let start = std::sync::Barrier::new(2);
    let initialize = || {
        start.wait();
        store.initialize()
    };
    std::thread::scope(|scope| {
        let other = scope.spawn(initialize);
        let results = [initialize(), other.join().unwrap()];
        assert!(results.contains(&Ok(())));
        assert!(results.contains(&Err(Error::Occupied)));
    });
    store.open(LOCK).unwrap();
    assert_eq!(fs::read_dir(&store.root).unwrap().count(), 1);
}

#[test]
fn opening_never_recreates_missing_or_corrupt_state() {
    let (_dir, store) = fixture();
    let path = store.root.join(DATABASE);
    assert!(matches!(store.open(LOCK), Err(Error::Missing)));
    assert!(!path.exists());
    for bytes in [b"".as_slice(), b"non-database-marker"] {
        fs::write(&path, bytes).unwrap();
        mode(&path, 0o600);
        assert!(store.open(LOCK).is_err());
        assert_eq!(store.initialize(), Err(Error::Occupied));
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
}

#[test]
fn rejects_checkout_and_linked_or_writable_parents_including_trailing_slashes() {
    let (_dir, store) = fixture();
    let root = &store.root;
    let project = &store.checkout;
    assert!(Store::new(Path::new("relative"), project).is_err());
    assert!(Store::new(root, root.parent().unwrap()).is_err());
    assert!(Store::new(&project.join("../private-marker"), project).is_err());
    let link = root.with_file_name("alias");
    symlink(root, &link).unwrap();
    assert!(Store::new(&link.join(""), project).is_err());
    let sub = root.join("child");
    fs::create_dir(&sub).unwrap();
    mode(&sub, 0o700);
    assert!(Store::new(&link.join("child"), project).is_err());
    mode(root, 0o770);
    assert!(Store::new(&sub, project).is_err());
    assert_eq!(store.initialize(), Err(Error::Unsafe));
}

#[test]
fn links_and_shared_modes_are_rejected_before_sqlite_reads_any_file() {
    for name in AUXILIARY.into_iter().chain([DATABASE]) {
        let (_dir, store) = fixture();
        if name != DATABASE {
            store.initialize().unwrap();
        }
        let outside = store.checkout.join("outside");
        fs::write(&outside, b"unchanged").unwrap();
        mode(&outside, 0o600);
        let path = store.root.join(name);
        symlink(&outside, &path).unwrap();
        assert!(matches!(store.open(LOCK), Err(Error::Unsafe)));
        fs::remove_file(&path).unwrap();
        fs::hard_link(&outside, &path).unwrap();
        assert!(matches!(store.open(LOCK), Err(Error::Unsafe)));
        fs::remove_file(&path).unwrap();
        fs::write(&path, b"shared").unwrap();
        mode(&path, 0o640);
        assert!(matches!(store.open(LOCK), Err(Error::Unsafe)));
        assert_eq!(fs::read(&outside).unwrap(), b"unchanged");
    }
}

#[test]
fn an_existing_database_is_never_adopted_or_repaired() {
    let (_dir, store) = fixture();
    let path = store.root.join(DATABASE);
    let db = rusqlite::Connection::open(&path).unwrap();
    mode(&path, 0o600);
    db.execute_batch("CREATE TABLE unrelated(value INTEGER); PRAGMA user_version = 1;")
        .unwrap();
    drop(db);
    let before = fs::read(&path).unwrap();
    assert!(matches!(store.open(LOCK), Err(Error::Invalid)));
    assert_eq!(fs::read(path).unwrap(), before);
}

#[test]
fn a_missing_queue_table_does_not_reset_capacity() {
    let (_dir, store) = fixture();
    store.initialize().unwrap();
    let db = rusqlite::Connection::open(store.root.join(DATABASE)).unwrap();
    db.execute_batch("DROP TABLE tickets").unwrap();
    drop(db);
    assert!(matches!(store.open(LOCK), Err(Error::Invalid)));
}

#[test]
fn a_locked_database_reports_busy_without_leaking_details() {
    let (_dir, store) = fixture();
    store.initialize().unwrap();
    let writer = store.open(LOCK).unwrap();
    writer.0.execute_batch("BEGIN EXCLUSIVE").unwrap();
    let Err(error) = store.open(Duration::ZERO) else {
        panic!()
    };
    assert_eq!(serde_json::to_string(&error).unwrap(), r#""busy""#);
    writer.0.execute_batch("ROLLBACK").unwrap();
    store.open(LOCK).unwrap();
}

#[test]
fn leftover_journals_prevent_initialization() {
    for name in AUXILIARY {
        let (_dir, store) = fixture();
        let orphan = store.root.join(name);
        fs::write(&orphan, b"marker").unwrap();
        mode(&orphan, 0o600);
        assert_eq!(store.initialize(), Err(Error::Occupied));
        assert_eq!(fs::read(orphan).unwrap(), b"marker");
        assert!(!store.root.join(DATABASE).exists());
    }
}

#[test]
fn sessions_can_open_the_queue_while_another_commits() {
    let (_dir, store) = fixture();
    store.initialize().unwrap();
    let mut writer = store.open(LOCK).unwrap();
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            for _ in 0..32 {
                store.open(LOCK).unwrap();
            }
        });
        start.wait();
        for _ in 0..16 {
            let t = writer
                .enqueue(now, NonZeroU32::MIN, NonZeroU32::MIN)
                .unwrap();
            assert!(writer.cancel(&t).unwrap());
        }
    });
    let db = store.open(LOCK).unwrap().0;
    let count: i64 = db
        .query_row("SELECT count(*) FROM tickets", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
    #[cfg(target_os = "macos")]
    assert!(
        db.pragma_query_value(None, "fullfsync", |row| row.get::<_, bool>(0))
            .unwrap()
    );
}
