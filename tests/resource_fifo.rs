#[cfg(not(any(target_os = "linux", target_os = "macos")))]
#[path = "../src/resources/mod.rs"]
pub mod resources;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use ariki::resources;
use resources::Ticket;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use resources::{admission::Poll, policy::Policy};
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::num::NonZeroU32;

use resources::{Admission, Instant, Queue};
use rusqlite::Connection;
use std::sync::{Barrier, mpsc};
use std::time::Duration;

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn reserve(
    q: &mut Queue,
    ticket: &Ticket,
    now: impl FnOnce() -> rusqlite::Result<Instant>,
    slots: u32,
) -> Admission {
    q.reserve(ticket, || Ok((now()?, slots.try_into().unwrap())))
        .unwrap()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn reserve(
    q: &mut Queue,
    ticket: &Ticket,
    now: impl FnOnce() -> rusqlite::Result<Instant>,
    slots: u32,
) -> Admission {
    let config = format!("max_concurrent={slots}\nmin_idle_percent=0\nmax_wait_seconds=1");
    let policy = Policy::read(toml::from_str(&config).unwrap()).unwrap();
    let Poll::Queue(result) = q
        .poll(ticket, || Ok((now()?, policy)), None, NonZeroU32::MIN)
        .unwrap()
    else {
        panic!("disabled CPU check requested a sample")
    };
    result
}

const N: usize = 50;
const TIMEOUT: Duration = Duration::from_secs(60);

fn clock() -> rusqlite::Result<Instant> {
    Ok(Instant {
        boot: [7; 16],
        millis: 0,
    })
}

#[test]
fn independent_clients_admit_once_in_commit_order() {
    for slots in [1, 2] {
        race(slots);
    }
}

fn race(slots: u32) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("queue.db");
    let audit = Connection::open(&path).unwrap();
    Queue::open(Connection::open(&path).unwrap(), Duration::from_secs(10)).unwrap();
    audit
        .execute_batch(
            "CREATE TABLE starts(ticket INTEGER UNIQUE, active INTEGER);
         CREATE TRIGGER record_start AFTER UPDATE OF reserved ON tickets WHEN new.reserved = 1
         BEGIN
            INSERT INTO starts SELECT new.sequence, count(*) FROM tickets WHERE reserved = 1;
         END;",
        )
        .unwrap();
    let start = Barrier::new(N);
    let (send, receive) = mpsc::channel();
    std::thread::scope(|scope| {
        for client in 0..N {
            let queue =
                Queue::open(Connection::open(&path).unwrap(), Duration::from_secs(10)).unwrap();
            let start = &start;
            let send = send.clone();
            // Stagger only waiting polls. Synchronized 5 ms writes can starve
            // a client still trying to enqueue on a busy filesystem.
            let pause = Duration::from_millis(50 + client as u64);
            scope.spawn(move || contend(queue, start, send, slots, pause));
        }
        drop(send);
        let mut held = std::collections::VecDeque::new();
        for _ in 0..N {
            held.push_back(receive.recv_timeout(TIMEOUT).unwrap());
            if held.len() == slots as usize {
                held.pop_front().unwrap().send(()).unwrap();
            }
        }
        for permit in held {
            permit.send(()).unwrap();
        }
    });
    let mut query = audit
        .prepare("SELECT ticket, active FROM starts ORDER BY rowid")
        .unwrap();
    let rows = query
        .query_map([], |r| Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?)))
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(rows.len(), N);
    assert_eq!(rows.iter().map(|row| row.1).max(), Some(slots));
    for (i, (ticket, _)) in rows.iter().enumerate() {
        assert_eq!(*ticket as usize, i + 1);
    }
    assert_eq!(
        audit
            .query_row("SELECT count(*) FROM tickets", [], |r| r.get::<_, u32>(0))
            .unwrap(),
        0
    );
}

fn contend(
    mut queue: Queue,
    start: &Barrier,
    send: mpsc::Sender<mpsc::Sender<()>>,
    slots: u32,
    pause: Duration,
) {
    start.wait();
    let ticket = queue
        .enqueue(clock, 1000.try_into().unwrap(), 100.try_into().unwrap())
        .unwrap();
    let until = std::time::Instant::now() + TIMEOUT;
    loop {
        assert!(std::time::Instant::now() < until, "stranded ticket");
        match reserve(&mut queue, &ticket, clock, slots) {
            Admission::AlreadyReserved(_) | Admission::Gone => panic!("lost ticket"),
            Admission::Waiting(_) => std::thread::sleep(pause),
            Admission::Reserved(permit) => {
                let (resume, hold) = mpsc::channel();
                send.send(resume).unwrap();
                hold.recv_timeout(TIMEOUT).unwrap();
                assert!(queue.release(&permit).unwrap());
                break;
            }
        }
    }
}

#[test]
fn abrupt_exit_before_and_after_commit() {
    if std::env::args().any(|arg| arg == "--exact")
        && let Ok(phase) = std::fs::read_to_string("resource-test-phase")
    {
        exit_during_reservation(&phase);
    }
    for (phase, code) in [("before", 42), ("after", 43)] {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("resource-test-phase"), phase).unwrap();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "abrupt_exit_before_and_after_commit"])
            .current_dir(dir.path())
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(code));
        let mut q = Queue::open(
            Connection::open(dir.path().join("queue.db")).unwrap(),
            TIMEOUT,
        )
        .unwrap();
        let now = || {
            Ok(Instant {
                millis: 101,
                ..clock()?
            })
        };
        let next = q
            .enqueue(now, 1000.try_into().unwrap(), 100.try_into().unwrap())
            .unwrap();
        let result = reserve(&mut q, &next, now, 1);
        assert!(matches!(
            (phase, result),
            ("before", Admission::Reserved(_)) | ("after", Admission::Waiting(_))
        ));
    }
}

fn exit_during_reservation(phase: &str) -> ! {
    std::fs::File::create_new("queue.db").unwrap();
    let mut q = Queue::open(Connection::open("queue.db").unwrap(), TIMEOUT).unwrap();
    let t = q
        .enqueue(clock, 1000.try_into().unwrap(), 100.try_into().unwrap())
        .unwrap();
    let result = reserve(
        &mut q,
        &t,
        || {
            if phase == "before" {
                std::process::exit(42);
            }
            clock()
        },
        1,
    );
    assert!(matches!(result, Admission::Reserved(_)));
    std::process::exit(43);
}
