//! RFC 0008 decision experiment. No CLI, imported reports or repository code execution.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Verdict {
    Proven,
    NotProven,
    NotFixed,
    Unconfirmed,
    Unknown,
}

#[derive(Clone, Copy, PartialEq)]
enum Outcome {
    Pass,
    // A blank ID means the runner could not identify the assertion.
    Assertion(&'static str),
    Skipped,
    Error,
}

type Case = (&'static str, Outcome);

#[derive(Clone)]
struct Run {
    // A trusted adapter compares the test inputs before interpreting results.
    original_inputs: Option<&'static str>,
    added_test: Option<&'static str>,
    completed: bool,
    success: bool,
    cases: Vec<Case>,
}

impl Run {
    fn observations(&self) -> Option<BTreeMap<&'static str, Outcome>> {
        let cases: BTreeMap<_, _> = self.cases.iter().copied().collect();
        if !self.completed || cases.is_empty() || cases.len() != self.cases.len() {
            return None;
        }
        if cases
            .values()
            .any(|v| matches!(v, Outcome::Skipped | Outcome::Error))
        {
            return None;
        }
        if cases.keys().any(|id| id.trim().is_empty()) {
            return None;
        }
        let all_pass = cases.values().all(|&v| v == Outcome::Pass);
        (self.success == all_pass).then_some(cases)
    }
}

struct Experiment {
    target: &'static str,
    expected: Option<&'static str>,
    control: Run,
    before: Run,
    after: Run,
}

impl Experiment {
    fn verdict(&self) -> Verdict {
        self.compare().unwrap_or(Verdict::Unknown)
    }

    fn same_inputs(&self) -> Option<()> {
        let original = self.control.original_inputs?;
        let added = self.before.added_test?;
        if original.is_empty() || added.is_empty() || self.control.added_test.is_some() {
            return None;
        }
        (self.before.original_inputs? == original
            && self.after.original_inputs? == original
            && self.after.added_test? == added)
            .then_some(())
    }

    fn compare(&self) -> Option<Verdict> {
        self.same_inputs()?;
        let control = self.control.observations()?;
        let mut before = self.before.observations()?;
        let mut after = self.after.observations()?;
        let prior = before.remove(self.target)?;
        let fixed = after.remove(self.target)?;
        // A missing neighbor, extra failure or different selection invalidates the comparison.
        if !self.control.success || before != control || after != control {
            return None;
        }
        match (prior, fixed) {
            (Outcome::Pass, _) => Some(Verdict::NotProven),
            (Outcome::Assertion(a), Outcome::Assertion(b)) => {
                Some(if a == b && self.confirm(a) == Verdict::Proven {
                    Verdict::NotFixed
                } else {
                    Verdict::Unconfirmed
                })
            }
            (Outcome::Assertion(id), Outcome::Pass) => Some(self.confirm(id)),
            _ => None,
        }
    }

    fn confirm(&self, id: &str) -> Verdict {
        match self.expected {
            Some(expected) if !expected.trim().is_empty() && expected == id => Verdict::Proven,
            _ => Verdict::Unconfirmed,
        }
    }
}

fn trial() -> Experiment {
    let control = Run {
        original_inputs: Some("original suite and fixtures"),
        added_test: None,
        completed: true,
        success: true,
        cases: vec![("clean", Outcome::Pass)],
    };
    let mut after = control.clone();
    after.added_test = Some("new test bytes");
    after.cases.push(("dirty", Outcome::Pass));
    let mut before = after.clone();
    before.success = false;
    before.cases[1].1 = Outcome::Assertion("expected-unknown");
    Experiment {
        target: "dirty",
        expected: Some("expected-unknown"),
        control,
        before,
        after,
    }
}

#[test]
fn only_the_expected_transition_with_a_stable_neighbor_is_proven() {
    let mut sample = trial();
    sample.after.cases.reverse();
    assert_eq!(sample.verdict(), Verdict::Proven);
    for expected in [None, Some(""), Some("unknown"), Some("different")] {
        sample.expected = expected;
        assert_eq!(sample.verdict(), Verdict::Unconfirmed);
    }
}

#[test]
fn always_green_and_still_broken_are_distinct() {
    let mut sample = trial();
    sample.after = sample.before.clone();
    assert_eq!(sample.verdict(), Verdict::NotFixed);
    let mut sample = trial();
    sample.before = sample.after.clone();
    assert_eq!(sample.verdict(), Verdict::NotProven);
}

#[test]
fn infrastructure_errors_and_missing_or_duplicate_tests_are_inconclusive() {
    for phase in 0..3 {
        for change in 0..7 {
            let mut sample = trial();
            let run = [&mut sample.control, &mut sample.before, &mut sample.after]
                .into_iter()
                .nth(phase)
                .unwrap();
            match change {
                0 => run.completed = false,
                1 => run.success = !run.success,
                2 => run.cases.push(run.cases[0]),
                3 => run.cases.clear(),
                4 => run.cases[0].1 = Outcome::Skipped,
                5 => run.cases[0].0 = "",
                _ => run.cases[0].1 = Outcome::Error,
            }
            assert_eq!(sample.verdict(), Verdict::Unknown, "{phase} {change}");
        }
    }
}

#[test]
fn unrelated_failure_or_changed_selection_cannot_prove_the_fix() {
    let mut sample = trial();
    sample.before.cases[0].1 = Outcome::Assertion("expected-unknown");
    assert_eq!(sample.verdict(), Verdict::Unknown);
    let mut sample = trial();
    sample.after.cases[0].0 = "different";
    assert_eq!(sample.verdict(), Verdict::Unknown);
    let mut sample = trial();
    sample.after.cases.pop();
    assert_eq!(sample.verdict(), Verdict::Unknown);
    let mut sample = trial();
    sample.before.cases[1].1 = Outcome::Error;
    assert_eq!(sample.verdict(), Verdict::Unknown);
}

#[test]
fn require_stable_test_bytes_and_original_inputs() {
    for value in [None, Some("changed"), Some("")] {
        let mut sample = trial();
        sample.after.added_test = value;
        assert_eq!(sample.verdict(), Verdict::Unknown);
        let mut sample = trial();
        sample.before.original_inputs = value;
        assert_eq!(sample.verdict(), Verdict::Unknown);
        let mut sample = trial();
        sample.after.original_inputs = value;
        assert_eq!(sample.verdict(), Verdict::Unknown);
    }
}

#[test]
fn original_cases_must_be_named_and_green_in_every_run() {
    let mut sample = trial();
    for run in [&mut sample.control, &mut sample.before, &mut sample.after] {
        run.cases[0].0 = "";
    }
    assert_eq!(sample.verdict(), Verdict::Unknown);
    let mut sample = trial();
    sample.after.cases[0].1 = Outcome::Assertion("neighbor");
    sample.after.success = false;
    assert_eq!(sample.verdict(), Verdict::Unknown);
    for run in [&mut sample.control, &mut sample.before] {
        run.cases[0].1 = Outcome::Assertion("neighbor");
        run.success = false;
    }
    assert_eq!(sample.verdict(), Verdict::Unknown);
}

#[test]
fn blank_or_different_assertions_do_not_identify_the_original_bug() {
    let mut sample = trial();
    sample.after.success = false;
    sample.after.cases[1].1 = Outcome::Assertion("different");
    assert_eq!(sample.verdict(), Verdict::Unconfirmed);
    for blank in ["", "  "] {
        let mut sample = trial();
        sample.expected = Some(blank);
        sample.before.cases[1].1 = Outcome::Assertion(blank);
        assert_eq!(sample.verdict(), Verdict::Unconfirmed);
    }
}
