use super::*;
use rusqlite::Connection;

#[test]
fn only_a_due_head_accesses_storage_and_reports_uncertainty_once() {
    let db = Connection::open_in_memory().unwrap();
    let mut q = Queue::open(db, Duration::ZERO).unwrap();
    q.0.execute(
        "INSERT INTO tickets(boot, heartbeat, lease, deadline, reserved, supervisor, birth, scope)
        VALUES(zeroblob(16),0,1,1,1,42,1,0)",
        [],
    )
    .unwrap();
    let mut schedule = Schedule::new();
    assert_eq!(schedule.check(2, &mut q).unwrap(), None);
    assert_eq!(schedule.check(1, &mut q).unwrap(), Some(1));
    schedule.next = Instant::now();
    assert_eq!(schedule.check(1, &mut q).unwrap(), None);
    q.0.execute("DROP TABLE tickets", []).unwrap();
    schedule.next = Instant::now() + Duration::from_secs(60);
    assert_eq!(schedule.check(1, &mut q).unwrap(), None);
    schedule.next = Instant::now();
    assert!(schedule.check(1, &mut q).is_err());
}
