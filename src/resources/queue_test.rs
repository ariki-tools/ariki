use super::*;

fn time(millis: i64) -> Result<Instant> {
    Ok(Instant {
        boot: [1; 16],
        millis,
    })
}

fn queue() -> Queue {
    Queue::open(Connection::open_in_memory().unwrap(), Duration::ZERO).unwrap()
}

fn join(q: &mut Queue, wait: u32) -> Ticket {
    q.enqueue(
        || time(0),
        wait.try_into().unwrap(),
        100.try_into().unwrap(),
    )
    .unwrap()
}

fn poll(q: &mut Queue, t: &Ticket, now: i64, limit: u32) -> Admission {
    q.reserve(t, || Ok((time(now)?, limit.try_into().unwrap())))
        .unwrap()
}

fn take(q: &mut Queue, t: &Ticket, now: i64) -> Reservation {
    let Admission::Reserved(slot) = poll(q, t, now, 1) else {
        panic!("expected a slot")
    };
    slot
}

#[test]
fn renewal_preserves_order_and_cancel_cannot_release() {
    let mut q = queue();
    let first = join(&mut q, 10);
    let slot = take(&mut q, &first, 0);
    let a = join(&mut q, 100);
    let b = join(&mut q, 100);
    assert!(matches!(poll(&mut q, &a, 11, 1), Admission::Waiting(_)));
    assert!(!q.cancel(&first).unwrap());
    assert!(q.release(&slot).unwrap());
    assert!(!q.release(&slot).unwrap());
    assert!(matches!(poll(&mut q, &b, 12, 1), Admission::Waiting(_)));
    assert!(q.cancel(&a).unwrap());
    assert!(matches!(poll(&mut q, &a, 13, 1), Admission::Gone));
    take(&mut q, &b, 13);
}

#[test]
fn expired_head_cannot_resume_or_renew() {
    let mut q = queue();
    let head = join(&mut q, 10);
    let next = join(&mut q, 20);
    take(&mut q, &next, 10);
    assert!(matches!(poll(&mut q, &head, 10, 2), Admission::Gone));
}

#[test]
fn reduced_limit_retains_old_reservations() {
    let mut q = queue();
    let a = join(&mut q, 1);
    let b = join(&mut q, 1);
    let c = join(&mut q, 100);
    let first = take(&mut q, &a, 0);
    let Admission::Reserved(second) = poll(&mut q, &b, 0, 2) else {
        panic!()
    };
    assert!(q.release(&first).unwrap());
    assert!(matches!(poll(&mut q, &c, 99, 1), Admission::Waiting(_)));
    assert!(q.release(&second).unwrap());
    take(&mut q, &c, 99);
}

#[test]
fn foreign_owner_cannot_cancel_or_reserve() {
    let mut q = queue();
    let t = join(&mut q, 100);
    let mut fake = Ticket {
        sequence: t.sequence,
        owner: t.owner,
    };
    fake.owner[0] ^= 1;
    assert!(!q.cancel(&fake).unwrap());
    assert!(matches!(poll(&mut q, &fake, 0, 1), Admission::Gone));
    take(&mut q, &t, 0);
    let Admission::AlreadyReserved(existing) = poll(&mut q, &t, 1, 2) else {
        panic!()
    };
    assert!(q.release(&existing).unwrap());
}

#[test]
fn reboot_retires_previous_epoch_only_for_a_current_waiter() {
    let mut q = queue();
    let t = join(&mut q, 100);
    let stale = take(&mut q, &t, 0);
    let old_head = join(&mut q, 100);
    let reboot = || {
        Ok(Instant {
            boot: [2; 16],
            millis: 0,
        })
    };
    let fresh = q
        .enqueue(reboot, 50.try_into().unwrap(), 20.try_into().unwrap())
        .unwrap();
    let Admission::Reserved(current) = q
        .reserve(&fresh, || Ok((reboot()?, NonZeroU32::MIN)))
        .unwrap()
    else {
        panic!()
    };
    assert!(matches!(poll(&mut q, &old_head, 1, 1), Admission::Gone));
    assert!(!q.release(&stale).unwrap());
    assert!(q.release(&current).unwrap());
}

#[test]
fn writer_lock_and_failed_commit_never_return_a_permit() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let mut q = Queue::open(Connection::open(file.path()).unwrap(), Duration::ZERO).unwrap();
    let other = Connection::open(file.path()).unwrap();
    let head = join(&mut q, 100);
    other
        .execute_batch("PRAGMA journal_mode = DELETE; BEGIN IMMEDIATE")
        .unwrap();
    assert!(
        q.reserve(&head, || panic!("clock read before lock"))
            .is_err()
    );
    other
        .execute_batch("ROLLBACK; BEGIN; SELECT * FROM tickets")
        .unwrap();
    let mut locked = false;
    let Err(error) = q.reserve(&head, || {
        locked = true;
        Ok((time(1)?, NonZeroU32::MIN))
    }) else {
        panic!()
    };
    assert!(locked);
    assert_eq!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseBusy)
    );
    other.execute_batch("ROLLBACK").unwrap();
    take(&mut q, &head, 2);
}

#[test]
fn a_disconnected_owner_keeps_capacity_until_explicit_release() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let open = || Queue::open(Connection::open(file.path()).unwrap(), Duration::ZERO).unwrap();
    let mut q = open();
    let t = join(&mut q, 1);
    let slot = take(&mut q, &t, 0);
    drop(q);
    let mut next = open();
    let waiter = join(&mut next, 100);
    assert!(matches!(
        poll(&mut next, &waiter, 90, 1),
        Admission::Waiting(_)
    ));
    assert!(next.release(&slot).unwrap());
    take(&mut next, &waiter, 90);
}

#[test]
fn full_database_rolls_back_admission() {
    let mut q = queue();
    let t = join(&mut q, 10);
    q.0.execute_batch(
        "CREATE TABLE pressure(data BLOB);
         CREATE TRIGGER fill AFTER UPDATE OF reserved ON tickets
         BEGIN INSERT INTO pressure VALUES (zeroblob(1048576)); END;
         PRAGMA max_page_count = 32;",
    )
    .unwrap();
    let Err(error) = q.reserve(&t, || Ok((time(1)?, NonZeroU32::MIN))) else {
        panic!("expected storage failure")
    };
    assert_eq!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DiskFull)
    );
    q.0.execute_batch("DROP TRIGGER fill").unwrap();
    take(&mut q, &t, 2);
}

#[test]
fn timeout_at_deadline_is_final_even_when_capacity_is_free() {
    let mut q = queue();
    let t = join(&mut q, 10);
    assert!(matches!(poll(&mut q, &t, 10, 1), Admission::Gone));
    assert!(!q.cancel(&t).unwrap());
    let fresh = join(&mut q, 20);
    assert!(fresh.sequence > t.sequence);
    take(&mut q, &fresh, 11);
}

#[test]
fn silent_head_loses_its_turn_while_a_renewed_waiter_survives() {
    let mut q = queue();
    let head = join(&mut q, 500);
    let live = join(&mut q, 500);
    assert!(matches!(poll(&mut q, &live, 90, 1), Admission::Waiting(_)));
    take(&mut q, &live, 100);
    assert!(matches!(poll(&mut q, &head, 101, 2), Admission::Gone));
}

#[test]
fn incompatible_schema_is_rejected() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("PRAGMA user_version = 2").unwrap();
    assert!(Queue::open(db, Duration::ZERO).is_err());
}

#[test]
fn wait_status_tracks_the_queue_without_extending_the_deadline() {
    use status::Reason;
    let mut q = queue();
    let running = join(&mut q, 1);
    let slot = take(&mut q, &running, 0);
    let head = join(&mut q, 500);
    let second = join(&mut q, 500);
    let Admission::Waiting(front) = poll(&mut q, &head, 70, 1) else {
        panic!()
    };
    assert_eq!(front.reason(), Reason::Capacity);
    assert_eq!((front.position, front.depth), (1, 2));
    let Admission::Waiting(status) = poll(&mut q, &second, 80, 1) else {
        panic!()
    };
    assert_eq!(status.reason(), Reason::EarlierTickets);
    assert_eq!((status.position, status.depth, status.active), (2, 2, 1));
    assert_eq!(status.deadline_remaining_ms, 420);
    assert!(q.cancel(&head).unwrap());
    for now in [160, 240, 320, 400, 480] {
        let Admission::Waiting(status) = poll(&mut q, &second, now, 1) else {
            panic!()
        };
        assert_eq!(status.reason(), Reason::Capacity);
        assert_eq!((status.position, status.depth, status.active), (1, 1, 1));
        assert_eq!(status.deadline_remaining_ms, 500 - now as u32);
    }
    assert!(q.release(&slot).unwrap());
    assert!(matches!(poll(&mut q, &second, 500, 1), Admission::Gone));
}

#[test]
fn reloading_personal_limits_preserves_the_original_wait_budget() {
    let read = |slots, seconds| {
        let table =
            format!("max_concurrent = {slots}\nmin_idle_percent = 0\nmax_wait_seconds = {seconds}");
        policy::Policy::read(toml::from_str(&table).unwrap()).unwrap()
    };
    let mut q = queue();
    let first = join(&mut q, 100);
    let _slot = take(&mut q, &first, 0);
    let initial = read(1, 2);
    let t = q
        .enqueue(|| time(1), initial.wait_ms, 50.try_into().unwrap())
        .unwrap();
    let Admission::Waiting(status) = q.reserve(&t, || Ok((time(11)?, read(1, 9).slots))).unwrap()
    else {
        panic!()
    };
    assert_eq!(status.deadline_remaining_ms, 1990);
    assert_eq!(status.limit.get(), 1);
    assert!(matches!(
        q.reserve(&t, || Ok((time(12)?, read(2, 9).slots))).unwrap(),
        Admission::Reserved(_)
    ));
}

#[test]
fn a_lone_waiter_cannot_revive_its_own_expired_lease() {
    let mut q = queue();
    let t = join(&mut q, 500);
    assert!(matches!(poll(&mut q, &t, 100, 1), Admission::Gone));
    assert!(!q.cancel(&t).unwrap());
}
