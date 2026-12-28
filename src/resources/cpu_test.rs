use super::*;

fn time(millis: i64) -> Instant {
    Instant {
        boot: [3; 16],
        millis,
    }
}

fn reading(millis: i64, ticks: Option<Ticks>) -> Reading {
    Reading {
        at: time(millis),
        ticks,
    }
}

fn mac(millis: i64, counts: [u32; 4]) -> Reading {
    reading(millis, Ticks::macos(1, &counts))
}

fn decide(a: &Reading, b: &Reading, now: Instant) -> Decision {
    a.assess(b, &now, 200.try_into().unwrap(), 35)
}

#[test]
fn exact_threshold_is_ready_without_rounding_up() {
    let start = mac(0, [0; 4]);
    let end = mac(100, [60, 3, 35, 2]);
    assert_eq!(decide(&start, &end, time(200)), Decision::Ready(35));
    assert_eq!(
        decide(&start, &mac(100, [61, 3, 35, 2]), time(100)),
        Decision::Busy(34)
    );
}

#[test]
fn linux_excludes_guest_duplicates_and_treats_io_wait_as_busy() {
    let a = reading(0, Ticks::linux("cpu  1 2 3 4 5 6 7 8 0 0"));
    let b = reading(10, Ticks::linux("cpu  21 12 13 44 15 9 9 13 19 8"));
    assert_eq!(decide(&a, &b, time(10)), Decision::Ready(40));
    let large = Ticks([u64::MAX; 8]);
    assert_eq!(Ticks([0; 8]).idle_until(&large), Some(12));
}

#[test]
fn unavailable_requires_a_fresh_interval_with_missing_or_invalid_counters() {
    let a = mac(0, [1; 4]);
    for bad in [
        "",
        "cpu0 1 2 3 4 5 6 7 8",
        "cpu 1 2 3 4",
        "cpu 1 2 x 4 5 6 7 8",
    ] {
        assert!(Ticks::linux(bad).is_none());
    }
    assert_eq!(
        decide(&a, &reading(10, None), time(10)),
        Decision::Unavailable
    );
    for b in [mac(10, [1; 4]), mac(10, [0, 2, 99, 3])] {
        assert_eq!(decide(&a, &b, time(10)), Decision::Refresh);
    }
    assert_eq!(
        decide(&reading(0, None), &mac(10, [2; 4]), time(10)),
        Decision::Unavailable
    );
}

#[test]
fn suspend_reboot_and_reordered_samples_require_new_measurements() {
    let a = mac(0, [0; 4]);
    let b = mac(100, [1; 4]);
    let mut reboot = time(100);
    reboot.boot = [7; 16];
    for now in [time(99), time(201), reboot] {
        assert_eq!(decide(&a, &b, now), Decision::Refresh);
    }
    assert_eq!(
        decide(&a, &reading(9000, None), time(9000)),
        Decision::Refresh
    );
    assert_eq!(decide(&b, &a, time(100)), Decision::Refresh);
    assert_eq!(decide(&a, &a, time(0)), Decision::Refresh);
}

#[test]
fn native_counter_snapshot_is_readable() {
    let clock = Clock::open().unwrap();
    assert!(Reading::collect(&clock).unwrap().ticks.is_some());
}

#[test]
fn macos_validates_the_number_of_cpu_records() {
    assert!(Ticks::macos(0, &[]).is_none());
    assert!(Ticks::macos(2, &[1; 7]).is_none());
    let total = Ticks::macos(2, &[5, 1, 4, 0, 1, 1, 6, 2]).unwrap();
    assert_eq!(Ticks([0; 8]).idle_until(&total), Some(50));
}

use super::super::{
    Admission, Queue, Ticket,
    admission::{Interval, Poll},
    policy::Policy,
};
use rusqlite::Connection;
use std::time::Duration;

fn queue() -> Queue {
    Queue::open(Connection::open_in_memory().unwrap(), Duration::ZERO).unwrap()
}

fn join(q: &mut Queue, deadline: u32) -> Ticket {
    q.enqueue(
        || Ok(time(0)),
        deadline.try_into().unwrap(),
        100.try_into().unwrap(),
    )
    .unwrap()
}

fn poll(q: &mut Queue, ticket: &Ticket, now: i64, slots: u32, sample: Option<&Interval>) -> Poll {
    let text = format!("max_concurrent = {slots}\nmin_idle_percent = 35\nmax_wait_seconds = 1");
    let policy = Policy::read(toml::from_str(&text).unwrap()).unwrap();
    q.poll(
        ticket,
        || Ok((time(now), policy)),
        sample,
        50.try_into().unwrap(),
    )
    .unwrap()
}

fn ready() -> Interval {
    Interval {
        start: mac(1, [0; 4]),
        end: mac(10, [0, 0, 1, 0]),
    }
}

#[test]
fn only_the_head_with_available_capacity_requests_a_sample() {
    let mut q = queue();
    let head = join(&mut q, 200);
    let next = join(&mut q, 200);
    assert!(matches!(poll(&mut q, &head, 0, 1, None), Poll::Measure));
    assert!(q.0.is_autocommit());
    let busy = Interval {
        start: mac(1, [0; 4]),
        end: mac(10, [9, 0, 1, 0]),
    };
    assert!(matches!(
        poll(&mut q, &head, 10, 1, Some(&busy)),
        Poll::Busy {
            idle: 10,
            minimum: 35
        }
    ));
    assert!(matches!(
        poll(&mut q, &next, 10, 2, Some(&ready())),
        Poll::Queue(Admission::Waiting(_))
    ));
    let Poll::Queue(Admission::Reserved(slot)) = poll(&mut q, &head, 11, 1, Some(&ready())) else {
        panic!()
    };
    assert!(matches!(
        poll(&mut q, &next, 12, 1, None),
        Poll::Queue(Admission::Waiting(_))
    ));
    assert!(matches!(poll(&mut q, &next, 13, 2, None), Poll::Measure));
    assert!(matches!(
        poll(&mut q, &next, 14, 1, Some(&ready())),
        Poll::Queue(Admission::Waiting(_))
    ));
    assert!(q.release(&slot).unwrap());
    assert!(matches!(
        poll(&mut q, &next, 52, 1, Some(&ready())),
        Poll::Refresh
    ));
}

#[test]
fn late_results_cannot_revive_a_deadline_lease_or_cancelled_ticket() {
    for (deadline, now, cancel) in [(10, 10, false), (200, 100, false), (200, 10, true)] {
        let mut q = queue();
        let head = join(&mut q, deadline);
        assert!(matches!(poll(&mut q, &head, 0, 1, None), Poll::Measure));
        if cancel {
            assert!(q.cancel(&head).unwrap());
        }
        let measurement = Interval {
            start: mac(now - 1, [0; 4]),
            end: mac(now, [0, 0, 1, 0]),
        };
        assert!(matches!(
            poll(&mut q, &head, now, 1, Some(&measurement)),
            Poll::Queue(Admission::Gone)
        ));
    }
}

#[test]
fn missing_sensor_preserves_ownership_and_slot_cap() {
    let mut q = queue();
    let head = join(&mut q, 100);
    let next = join(&mut q, 100);
    let missing = Interval {
        start: reading(1, None),
        end: reading(10, None),
    };
    let Poll::Degraded(slot) = poll(&mut q, &head, 10, 1, Some(&missing)) else {
        panic!()
    };
    assert!(matches!(
        poll(&mut q, &head, 11, 1, Some(&missing)),
        Poll::Queue(Admission::AlreadyReserved(_))
    ));
    assert!(matches!(
        poll(&mut q, &next, 11, 1, Some(&missing)),
        Poll::Queue(Admission::Waiting(_))
    ));
    assert!(q.release(&slot).unwrap());
    assert!(matches!(
        poll(&mut q, &next, 52, 1, Some(&missing)),
        Poll::Refresh
    ));
}
