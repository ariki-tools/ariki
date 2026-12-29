use super::*;

#[test]
fn storage_diagnostics_keep_details_local() {
    let error = Failure::from(rusqlite::Error::InvalidParameterName("private".into()));
    assert_eq!(
        serde_json::to_string(&error).unwrap(),
        r#"{"status":"storage"}"#
    );
    assert!(matches!(
        error,
        Failure::Storage {
            source: rusqlite::Error::InvalidParameterName(_)
        }
    ));
}

fn queue() -> Queue {
    Queue::open(
        rusqlite::Connection::open_in_memory().unwrap(),
        std::time::Duration::ZERO,
    )
    .unwrap()
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn a_group_number_only_conflicts_in_the_original_boot_and_namespace() {
    let q = queue();
    q.0.execute(
        "INSERT INTO tickets
        (boot, heartbeat, lease, deadline, reserved, supervisor, birth, scope, leader, started)
        VALUES (?1, 0, 1, 1, 1, 10, 11, 12, 13, 14)",
        [[7u8; 16]],
    )
    .unwrap();
    let check = |boot, scope, group| guard_group(&q.0, [boot; 16], scope, group);
    assert!(matches!(check(7, 12, 13), Err(Failure::GroupConflict)));
    check(8, 12, 13).unwrap();
    check(7, 15, 13).unwrap();
    check(7, 12, 16).unwrap();
    assert!(matches!(check(7, 12, 0), Err(Failure::IdentityUnavailable)));
}

#[test]
fn clock_failure_leaves_no_ticket_and_is_distinct_from_storage() {
    let mut q = queue();
    let budget = NonZeroU32::MIN;
    let failed = || Err(rusqlite::Error::InvalidQuery);
    assert!(matches!(
        q.enqueue(failed, budget, budget),
        Err(Failure::ClockUnavailable)
    ));
    let first = q
        .enqueue(
            || {
                Ok(Instant {
                    boot: [1; 16],
                    millis: 0,
                })
            },
            budget,
            budget,
        )
        .unwrap();
    assert_eq!(first.sequence, 1);
}
