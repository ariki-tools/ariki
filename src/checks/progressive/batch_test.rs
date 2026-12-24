use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

#[test]
fn the_deadline_blocks_the_batch_before_starting_more_work() {
    let mut res = Findings::default();
    check(&mut res, &["a.rb"], Instant::now(), |_| panic!("expired"));
    assert!(res.problems[0].contains("timed out"));
}

#[test]
fn limits_concurrency_and_keeps_the_input_order() {
    let mut res = Findings::default();
    let running = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let deadline = Instant::now() + Duration::from_secs(10);
    let names = ["c.rb", "a.rb", "b.rb", "d.rb", "f.rb", "e.rb"];
    check(&mut res, &names, deadline, |file| {
        let count = running.fetch_add(1, Ordering::SeqCst) + 1;
        peak.fetch_max(count, Ordering::SeqCst);
        thread::sleep(Duration::from_millis(5));
        running.fetch_sub(1, Ordering::SeqCst);
        let mut report = Findings::default();
        report.note(file.to_string());
        Ok(report)
    });
    assert!(res.ok());
    assert_eq!(res.notes, names);
    assert!((1..=4).contains(&peak.load(Ordering::SeqCst)));
}
