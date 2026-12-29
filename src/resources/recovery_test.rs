use super::*;
use crate::resources::Admission;
use rusqlite::Connection;
use std::num::NonZeroU32;
use std::time::Duration;

fn reserved() -> Queue {
    let mut q = Queue::open(Connection::open_in_memory().unwrap(), Duration::ZERO).unwrap();
    let clock = Clock::open().unwrap();
    let budget = 60_000.try_into().unwrap();
    let ticket = q
        .enqueue(|| Ok(clock.now().unwrap()), budget, budget)
        .unwrap();
    let result = q
        .reserve(&ticket, || Ok((clock.now().unwrap(), NonZeroU32::MIN)))
        .unwrap();
    assert!(matches!(result, Admission::Reserved(_)));
    q
}

#[test]
fn live_supervisor_retains_capacity_without_leaking_identifiers() {
    let mut queue = reserved();
    let report = queue.recover().unwrap();
    assert_eq!(
        serde_json::to_value(report).unwrap(),
        serde_json::json!({
            "active":1,"uncertain":0,"released":0,"changed":0
        })
    );
    assert_eq!(snapshot(&queue.0).unwrap().len(), 1);
}

#[test]
fn invisible_processes_and_uncertain_groups_are_never_reclaimed() {
    let queue = reserved();
    let mut rows = snapshot(&queue.0).unwrap();
    let row = rows.pop().unwrap();
    assert_eq!(row.inspect(None, Some(row.scope)), Presence::Unknown);
    assert_eq!(row.inspect(Some(row.boot), None), Presence::Unknown);
    assert_eq!(group_presence(Group::Unknown), Presence::Unknown);
    for change in [
        "birth = birth + 1",
        "boot = zeroblob(16)",
        "scope = scope + 1",
    ] {
        let mut queue = reserved();
        queue
            .0
            .execute(&format!("UPDATE tickets SET {change}"), [])
            .unwrap();
        assert_eq!(queue.recover().unwrap().uncertain, 1);
    }
}

#[test]
fn stale_evidence_cannot_remove_a_new_generation_or_late_binding() {
    for change in [
        "sequence = sequence + 1",
        "owner = randomblob(16)",
        "boot = zeroblob(16)",
        "scope = scope + 1",
        "supervisor = supervisor + 1",
        "birth = birth + 1",
        "leader = 100, started = 101",
        "reserved = 0",
    ] {
        let mut q = reserved();
        let old = snapshot(&q.0).unwrap();
        q.0.execute(&format!("UPDATE tickets SET {change}"), [])
            .unwrap();
        assert_eq!(q.write(|db| retire(db, &old)).unwrap(), 0, "{change}");
        let remaining: i64 =
            q.0.query_row("SELECT count(*) FROM tickets", [], |r| r.get(0))
                .unwrap();
        assert_eq!(remaining, 1);
    }
}

#[test]
fn bound_evidence_requires_both_leader_and_start_time() {
    for change in ["leader = 102", "started = 102"] {
        let mut q = reserved();
        q.0.execute("UPDATE tickets SET leader = 100, started = 101", [])
            .unwrap();
        let old = snapshot(&q.0).unwrap();
        q.0.execute(&format!("UPDATE tickets SET {change}"), [])
            .unwrap();
        assert_eq!(q.write(|db| retire(db, &old)).unwrap(), 0, "{change}");
        assert_eq!(snapshot(&q.0).unwrap().len(), 1);
    }
}

#[test]
fn failed_batch_rolls_back_even_the_first_deletion() {
    let mut q = reserved();
    q.0.execute_batch(
        "
        INSERT INTO tickets(boot, heartbeat, lease, deadline, reserved, supervisor, birth, scope)
        SELECT boot, heartbeat, lease, deadline, reserved, supervisor, birth, scope FROM tickets;
        CREATE TRIGGER fail_second BEFORE DELETE ON tickets
        WHEN (SELECT count(*) FROM tickets) = 1
        BEGIN SELECT RAISE(ABORT, 'synthetic failure'); END;
    ",
    )
    .unwrap();
    let old = snapshot(&q.0).unwrap();
    assert_eq!(old.len(), 2);
    assert!(q.write(|db| retire(db, &old)).is_err());
    assert_eq!(snapshot(&q.0).unwrap().len(), 2);
    q.0.execute_batch("DROP TRIGGER fail_second").unwrap();
    assert_eq!(q.write(|db| retire(db, &old)).unwrap(), 2);
    assert_eq!(q.write(|db| retire(db, &old)).unwrap(), 0);
}
