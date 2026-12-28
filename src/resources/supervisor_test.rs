use super::*;
use crate::resources::clock::Clock;
use crate::resources::{Admission, Instant, Ticket};
use rusqlite::Connection;
use std::io::Read;
use std::num::NonZeroU32;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant as Deadline};

const LOCK: Duration = Duration::from_secs(2);
const FIXTURE: &str = "resources::supervisor::tests::worker_outlives_the_group_leader";

fn now() -> rusqlite::Result<Instant> {
    Ok(Clock::open().unwrap().now().unwrap())
}

fn enqueue(queue: &mut Queue) -> Ticket {
    let budget = 60_000.try_into().unwrap();
    queue.enqueue(now, budget, budget).unwrap()
}

fn reserve(queue: &mut Queue, ticket: &Ticket) -> Admission {
    queue
        .reserve(ticket, || Ok((now()?, NonZeroU32::MIN)))
        .unwrap()
}

fn acquire(queue: &mut Queue) -> Reservation {
    let ticket = enqueue(queue);
    let Admission::Reserved(slot) = reserve(queue, &ticket) else {
        panic!()
    };
    slot
}

fn fixture(role: &str) -> Command {
    let mut command = Command::new(std::env::current_exe().unwrap());
    command
        .arg0(role)
        .args(["--exact", FIXTURE])
        .stdout(Stdio::null());
    command
}

fn launch(dir: &Path, reader: PipeReader) -> io::Result<Child> {
    fixture("queue-leader")
        .current_dir(dir)
        .process_group(0)
        .stdin(reader)
        .spawn()
}

fn leader() -> ! {
    let mut grant = [0];
    if std::io::stdin().read_exact(&mut grant).is_err() || grant != [1] {
        std::fs::write("denied", []).unwrap();
        std::process::exit(77);
    }
    std::fs::write("started", []).unwrap();
    if Path::new("check-nesting").exists() {
        assert_group_conflict();
    }
    let mut worker = fixture("queue-worker")
        .stdin(Stdio::null())
        .spawn()
        .unwrap();
    wait_until(|| Path::new("alive").exists() || worker.try_wait().unwrap().is_some());
    assert!(Path::new("alive").exists());
    std::process::exit(23);
}

fn worker() -> ! {
    std::fs::write("alive", []).unwrap();
    if Path::new("check-nesting").exists() {
        wait_until(|| Path::new("leader-reaped").exists());
        assert_group_conflict();
        std::fs::write("checked", []).unwrap();
    }
    wait_until(|| Path::new("finish").exists());
    std::fs::write("worker-done", []).unwrap();
    std::process::exit(0);
}

fn wait_until(mut ready: impl FnMut() -> bool) {
    let deadline = Deadline::now() + Duration::from_secs(10);
    while !ready() {
        assert!(Deadline::now() < deadline, "fixture timeout");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn worker_outlives_the_group_leader() {
    match std::env::args().next().as_deref() {
        Some("queue-leader") => leader(),
        Some("queue-worker") => worker(),
        Some("queue-abort") => abort_after_grant(),
        Some("queue-unbound") => {
            let mut q = Queue::open(Connection::open("queue.db").unwrap(), LOCK).unwrap();
            let _slot = acquire(&mut q);
            std::process::exit(44);
        }
        Some("queue-before-grant") => abort_before_grant(),
        Some("queue-no-reader") => {
            wait_until(|| Path::new("finish").exists());
            std::process::exit(78);
        }
        _ => (),
    }
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("queue.db");
    let open = || Queue::open(Connection::open(&db).unwrap(), LOCK).unwrap();
    let mut queue = open();
    let slot = acquire(&mut queue);
    let stale = Reservation(slot.0.clone());
    let mut job = Job::start(&mut queue, slot, |reader| launch(dir.path(), reader));
    let status = job.session.as_mut().unwrap().child.wait().unwrap();
    assert_eq!(status.code(), Some(23));
    assert!(dir.path().join("alive").exists());
    let mut other = open();
    assert!(!other.release(&stale).unwrap());
    assert_eq!(job.poll(), Ok(State::Draining));
    let next = enqueue(&mut other);
    assert!(matches!(reserve(&mut other, &next), Admission::Waiting(_)));
    std::fs::write(dir.path().join("finish"), []).unwrap();
    wait_until(|| job.poll().unwrap() == State::Finished(status));
    assert!(matches!(reserve(&mut other, &next), Admission::Reserved(_)));
    assert_eq!(job.poll(), Ok(State::Finished(status)));
}

#[test]
fn an_uncommitted_binding_never_grants_launch() {
    let dir = tempfile::tempdir().unwrap();
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    queue.0.execute_batch("PRAGMA query_only = ON").unwrap();
    let mut job = Job::start(&mut queue, slot, |reader| launch(dir.path(), reader));
    job.session.as_mut().unwrap().child.wait().unwrap();
    assert_eq!(job.poll(), Err(Failure::Storage));
    job.cleanup
        .queue
        .0
        .execute_batch("PRAGMA query_only = OFF")
        .unwrap();
    assert_eq!(job.poll(), Ok(State::NotStarted(Failure::Storage)));
    acquire(&mut queue);
    assert!(!dir.path().join("started").exists());
}

#[test]
fn failed_spawn_releases_the_unbound_slot() {
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut failed = Job::start(&mut queue, slot, |_| Err(io::ErrorKind::NotFound.into()));
    assert_eq!(failed.poll(), Ok(State::NotStarted(Failure::Spawn)));
    acquire(&mut queue);
}

#[test]
fn pipe_creation_failure_never_spawns_and_returns_capacity() {
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let pipe = Err(io::Error::from_raw_os_error(libc::EMFILE));
    let mut job = Job::launch(&mut queue, slot, pipe, |_| panic!("spawned"));
    assert_eq!(job.poll(), Ok(State::NotStarted(Failure::Spawn)));
    acquire(&mut queue);
}

#[test]
fn a_closed_gate_after_binding_allows_cleanup_only_after_exit() {
    let dir = tempfile::tempdir().unwrap();
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut job = Job::start(&mut queue, slot, |reader| {
        drop(reader);
        fixture("queue-no-reader")
            .current_dir(dir.path())
            .process_group(0)
            .spawn()
    });
    assert_eq!(job.poll(), Ok(State::Stopping));
    let next = enqueue(job.cleanup.queue);
    assert!(matches!(
        reserve(job.cleanup.queue, &next),
        Admission::Waiting(_)
    ));
    std::fs::write(dir.path().join("finish"), []).unwrap();
    job.session.as_mut().unwrap().child.wait().unwrap();
    assert_eq!(job.poll(), Ok(State::NotStarted(Failure::Handshake)));
    assert!(matches!(
        reserve(job.cleanup.queue, &next),
        Admission::Reserved(_)
    ));
}

fn abort_after_grant() -> ! {
    let mut q = Queue::open(Connection::open("queue.db").unwrap(), LOCK).unwrap();
    let slot = acquire(&mut q);
    let _job = Job::start(&mut q, slot, |reader| launch(Path::new("."), reader));
    wait_until(|| Path::new("alive").exists());
    std::process::exit(42);
}

#[test]
fn abrupt_supervisor_exit_keeps_the_bound_slot() {
    let dir = tempfile::tempdir().unwrap();
    let status = fixture("queue-abort")
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(42));
    let db = Connection::open(dir.path().join("queue.db")).unwrap();
    let mut queue = Queue::open(db, LOCK).unwrap();
    let t = enqueue(&mut queue);
    assert!(matches!(reserve(&mut queue, &t), Admission::Waiting(_)));
    let report = queue.recover().unwrap();
    assert_eq!(report.released, 0);
    assert_eq!(report.active, 1);
    std::fs::write(dir.path().join("finish"), []).unwrap();
    wait_until(|| dir.path().join("worker-done").exists());
    assert!(matches!(reserve(&mut queue, &t), Admission::Waiting(_)));
    wait_until(|| queue.recover().unwrap().released == 1);
    assert_eq!(queue.recover().unwrap().released, 0);
    assert!(matches!(reserve(&mut queue, &t), Admission::Reserved(_)));
}

#[test]
fn identity_failure_closes_the_gate_and_reaps_the_helper() {
    let dir = tempfile::tempdir().unwrap();
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut job = Job::start(&mut queue, slot, |reader| {
        fixture("queue-leader")
            .current_dir(dir.path())
            .stdin(reader)
            .spawn()
    });
    job.session.as_mut().unwrap().child.wait().unwrap();
    assert_eq!(job.poll(), Ok(State::NotStarted(Failure::Identity)));
    assert!(!dir.path().join("started").exists());
    acquire(&mut queue);
}

#[test]
fn changed_start_time_blocks_cleanup_even_after_group_exit() {
    let dir = tempfile::tempdir().unwrap();
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut job = Job::start(&mut queue, slot, |reader| launch(dir.path(), reader));
    let status = job.session.as_mut().unwrap().child.wait().unwrap();
    job.cleanup
        .queue
        .0
        .execute("UPDATE tickets SET started = started + 1", [])
        .unwrap();
    std::fs::write(dir.path().join("finish"), []).unwrap();
    wait_until(|| job.poll() == Err(Failure::Ownership));
    let next = enqueue(job.cleanup.queue);
    assert!(matches!(
        reserve(job.cleanup.queue, &next),
        Admission::Waiting(_)
    ));
    job.cleanup
        .queue
        .0
        .execute(
            "UPDATE tickets SET started = started - 1 WHERE reserved = 1",
            [],
        )
        .unwrap();
    assert_eq!(job.poll(), Ok(State::Finished(status)));
}

fn abort_before_grant() -> ! {
    let mut q = Queue::open(Connection::open("queue.db").unwrap(), LOCK).unwrap();
    let slot = acquire(&mut q);
    let (reader, _writer) = io::pipe().unwrap();
    let child = launch(Path::new("."), reader).unwrap();
    let identity = binding::Binding::inspect(child.id()).unwrap();
    identity.bind(&mut q, &slot).unwrap();
    std::process::exit(43);
}

#[test]
fn losing_the_supervisor_after_commit_but_before_grant_denies_execution() {
    let dir = tempfile::tempdir().unwrap();
    let status = fixture("queue-before-grant")
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(43));
    wait_until(|| dir.path().join("denied").exists());
    assert!(!dir.path().join("started").exists());
    let db = Connection::open(dir.path().join("queue.db")).unwrap();
    let bound: i64 = db.query_row("SELECT count(*) FROM tickets WHERE reserved = 1 AND leader IS NOT NULL AND started IS NOT NULL", [], |r| r.get(0)).unwrap();
    assert_eq!(bound, 1);
    let mut q = Queue::open(db, LOCK).unwrap();
    wait_until(|| q.recover().unwrap().released == 1);
    acquire(&mut q);
}

#[test]
fn lost_cleanup_acknowledgement_keeps_the_original_status() {
    let dir = tempfile::tempdir().unwrap();
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut job = Job::start(&mut queue, slot, |reader| launch(dir.path(), reader));
    let status = job.session.as_mut().unwrap().child.wait().unwrap();
    job.cleanup.lose_ack = true;
    std::fs::write(dir.path().join("finish"), []).unwrap();
    wait_until(|| job.poll() == Err(Failure::Storage));
    assert_eq!(job.poll(), Ok(State::Finished(status)));
    assert_eq!(job.poll(), Ok(State::Finished(status)));
    acquire(&mut queue);
}

#[test]
fn a_lost_release_acknowledgement_does_not_erase_a_spawn_error() {
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    let mut job = Job::start(&mut queue, slot, |_| Err(io::ErrorKind::NotFound.into()));
    job.cleanup.lose_ack = true;
    assert_eq!(job.poll(), Err(Failure::Storage));
    assert_eq!(job.poll(), Ok(State::NotStarted(Failure::Spawn)));
    acquire(&mut queue);
}

#[test]
fn a_missing_slot_without_a_prior_matching_delete_is_not_success() {
    let mut queue = Queue::open(Connection::open_in_memory().unwrap(), LOCK).unwrap();
    let slot = acquire(&mut queue);
    assert!(queue.release(&slot).unwrap());
    let mut job = Job::start(&mut queue, slot, |_| Err(io::ErrorKind::NotFound.into()));
    assert_eq!(job.poll(), Err(Failure::Ownership));
    assert_eq!(job.poll(), Err(Failure::Ownership));
}

#[test]
fn two_sessions_recover_an_unbound_slot_only_once() {
    let dir = tempfile::tempdir().unwrap();
    let status = fixture("queue-unbound")
        .current_dir(dir.path())
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(44));
    let db = dir.path().join("queue.db");
    let barrier = std::sync::Barrier::new(2);
    let recover = || {
        let mut q = Queue::open(Connection::open(&db).unwrap(), LOCK).unwrap();
        barrier.wait();
        q.recover().unwrap().released
    };
    std::thread::scope(|scope| {
        let other = scope.spawn(recover);
        assert_eq!(recover() + other.join().unwrap(), 1);
    });
}

fn assert_group_conflict() {
    let mut q = Queue::open(Connection::open("queue.db").unwrap(), LOCK).unwrap();
    let budget = NonZeroU32::MIN;
    let Err(error) = q.enqueue(now, budget, budget) else {
        panic!("nested request joined its own queue");
    };
    assert_eq!(
        serde_json::to_string(&error).unwrap(),
        r#"{"status":"group_conflict"}"#
    );
}

#[test]
fn nested_leader_and_surviving_worker_never_join_the_fifo() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("check-nesting"), []).unwrap();
    let open = || Queue::open(Connection::open(root.join("queue.db")).unwrap(), LOCK).unwrap();
    let mut q = open();
    let slot = acquire(&mut q);
    let mut job = Job::start(&mut q, slot, |reader| launch(root, reader));
    let status = job.session.as_mut().unwrap().child.wait().unwrap();
    assert_eq!(status.code(), Some(23));
    std::fs::write(root.join("leader-reaped"), []).unwrap();
    wait_until(|| root.join("checked").exists());
    assert_eq!(job.poll(), Ok(State::Draining));
    let mut other = open();
    let next = enqueue(&mut other);
    assert_eq!(next.sequence, 2);
    assert!(matches!(reserve(&mut other, &next), Admission::Waiting(_)));
    std::fs::write(root.join("finish"), []).unwrap();
    wait_until(|| job.poll() == Ok(State::Finished(status)));
    assert!(matches!(reserve(&mut other, &next), Admission::Reserved(_)));
}
