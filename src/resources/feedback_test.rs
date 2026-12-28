use super::*;
use crate::resources::{Reservation, Ticket, status::Wait};
use serde_json::json;

fn wait(position: i64) -> Poll {
    Poll::Queue(Admission::Waiting(Wait {
        position,
        depth: 123,
        active: 3,
        limit: 2.try_into().unwrap(),
        deadline_remaining_ms: 900_000,
    }))
}

fn busy(idle: u8) -> Poll {
    Poll::Busy { idle, minimum: 35 }
}

fn slot() -> Reservation {
    Reservation(Ticket {
        sequence: 987654,
        owner: *b"synthetic-marker",
    })
}

#[test]
fn observations_have_a_closed_set_of_fields() {
    assert_eq!(Event::observe(&Poll::Measure), None);
    for (poll, expected) in [
        (Poll::Refresh, json!({"status":"refresh"})),
        (wait(2), json!({"status":"queued","pos":2})),
        (wait(1), json!({"status":"capacity","used":3,"limit":2})),
        (busy(21), json!({"status":"cpu","idle":21,"min":35})),
        (
            Poll::Degraded(slot()),
            json!({"status":"reserved_degraded"}),
        ),
        (
            Poll::Queue(Admission::Reserved(slot())),
            json!({"status":"reserved"}),
        ),
        (
            Poll::Queue(Admission::AlreadyReserved(slot())),
            json!({"status":"reconcile"}),
        ),
        (Poll::Queue(Admission::Gone), json!({"status":"gone"})),
    ] {
        let event = Event::observe(&poll).unwrap();
        assert_eq!(serde_json::to_value(event).unwrap(), expected);
    }
}

#[test]
fn ten_thousand_polls_have_a_fixed_feedback_budget() {
    for (mut feedback, expected) in [(Feedback::default(), 1), (Feedback::WithProgress, 2)] {
        let mut events = Vec::new();
        for i in 0..10_000 {
            let poll = match i % 4 {
                0 => Poll::Measure,
                1 => wait(4),
                2 => wait(1),
                _ => busy((i % 35) as u8),
            };
            events.extend(feedback.update(&poll));
        }
        events.extend(feedback.update(&Poll::Queue(Admission::Reserved(slot()))));
        events.extend(feedback.update(&Poll::Queue(Admission::AlreadyReserved(slot()))));
        assert_eq!(events.len(), expected);
        assert_eq!(events.last(), Some(&Event::Reserved));
        let bytes = events
            .iter()
            .map(|e| serde_json::to_vec(e).unwrap().len())
            .sum::<usize>();
        assert_eq!(bytes, if expected == 1 { 21 } else { 48 });
    }
}

#[test]
fn a_missing_ticket_and_an_existing_slot_never_imply_a_new_start() {
    for (poll, expected) in [
        (Poll::Queue(Admission::Gone), Event::Gone),
        (
            Poll::Queue(Admission::AlreadyReserved(slot())),
            Event::Reconcile,
        ),
        (Poll::Degraded(slot()), Event::ReservedDegraded),
    ] {
        let mut feedback = Feedback::default();
        assert_eq!(feedback.update(&wait(1)), None);
        assert_eq!(feedback.update(&poll), Some(expected));
        assert_eq!(feedback.update(&poll), None);
    }
}

#[test]
fn terminal_text_uses_the_same_observation() {
    for (poll, text) in [
        (Poll::Refresh, "Tests waiting · resampling CPU"),
        (wait(2), "Tests queued · #2"),
        (wait(1), "Tests · 3 used · limit 2"),
        (busy(21), "Tests waiting · CPU idle 21% < 35%"),
        (
            Poll::Queue(Admission::Gone),
            "Ticket unavailable · check job first",
        ),
        (
            Poll::Queue(Admission::AlreadyReserved(slot())),
            "Existing reservation · check job first",
        ),
        (
            Poll::Degraded(slot()),
            "Test slot reserved · CPU unavailable",
        ),
        (
            Poll::Queue(Admission::Reserved(slot())),
            "Test slot reserved",
        ),
    ] {
        assert_eq!(terminal(Event::observe(&poll).unwrap()), text);
    }
}

#[test]
fn completion_survives_suppression_and_is_distinct_from_admission() {
    use completion::Failure;
    use std::os::unix::process::ExitStatusExt;
    use std::process::ExitStatus;
    for (result, expected) in [
        (
            Ok(ExitStatus::from_raw(0)),
            json!({"status":"exited","code":0}),
        ),
        (
            Ok(ExitStatus::from_raw(143 << 8)),
            json!({"status":"exited","code":143}),
        ),
        (
            Ok(ExitStatus::from_raw(15)),
            json!({"status":"signaled","signal":15}),
        ),
        (
            Err(Failure::Launch),
            json!({"status":"supervisor_error","reason":"launch"}),
        ),
        (
            Err(Failure::Supervision),
            json!({"status":"supervisor_error","reason":"supervision"}),
        ),
    ] {
        let mut feedback = Feedback::WithProgress;
        assert_eq!(feedback.update(&Poll::Refresh), Some(Event::Refresh));
        for _ in 0..1000 {
            assert_eq!(feedback.update(&Poll::Refresh), None);
        }
        let admitted = Poll::Queue(Admission::Reserved(slot()));
        assert_eq!(feedback.update(&admitted), Some(Event::Reserved));
        assert_eq!(feedback.update(&admitted), None);
        assert_eq!(
            serde_json::to_value(feedback.finish(result)).unwrap(),
            expected
        );
    }
}

#[test]
fn queue_errors_end_the_wait_without_exposing_raw_diagnostics() {
    let mut feedback = Feedback::default();
    assert_eq!(feedback.update(&wait(1)), None);
    let failure = feedback.finish(Err(completion::Failure::Queue));
    assert_eq!(
        serde_json::to_value(failure).unwrap(),
        json!({"status":"supervisor_error","reason":"queue"})
    );
}
