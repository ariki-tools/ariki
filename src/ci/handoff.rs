//! Compare only local Git revisions. Imported CI results remain unverified claims.
use super::resolve_commit;
use crate::util::git_output;
use serde::Serialize;
use std::path::Path;
mod input;
use input::Evidence;

#[derive(Serialize)]
struct Comparison {
    schema: u8,
    revisions: &'static str,
    reported_ci: &'static str,
    head: Option<String>,
    base: Option<String>,
    cached_steps: usize,
    skipped_checks: usize,
    deployment: &'static str,
    next_action: &'static str,
}

mod checkout;
use checkout::compare;
fn assess(scope: &str, outcome: &str) -> (u8, &'static str) {
    match (scope, outcome) {
        ("stale", _) => (1, "rerun_local_ci"),
        ("match", "failed") => (1, "review_failure"),
        ("match", "passed") => (0, "verify_before_relying"),
        ("match", _) => (2, "review_incomplete_report"),
        _ => (2, "check_input_and_checkout"),
    }
}

impl Comparison {
    fn render(&self) {
        println!(
            "Git revisions: {}. Reported local CI: {}.",
            self.revisions, self.reported_ci
        );
        if let (Some(head), Some(base)) = (&self.head, &self.base) {
            println!("Reported HEAD {head} and base {base}.");
            println!(
                "Cached steps: {}. Skipped checks: {}.",
                self.cached_steps, self.skipped_checks
            );
        }
        println!("Report authenticity, current tools, policy and deployment are unverified.");
        println!(
            "{}",
            match self.next_action {
                "rerun_local_ci" => "Run local CI again against the intended base.",
                "review_failure" => "Review the failed steps in the original report.",
                "verify_before_relying" => "Run fresh checks before relying on this result.",
                "review_incomplete_report" => "Check for missing tools or inconsistent results.",
                _ => "Check the CI input, local base and working tree.",
            }
        );
    }
}

pub fn check(root: Option<&Path>, base: &str, json: bool) -> u8 {
    let report = input::read();
    let evidence = report.as_ref();
    let scope = root
        .zip(evidence)
        .and_then(|(dir, record)| compare(dir, base, record))
        .unwrap_or("unknown");
    let outcome = evidence.map(Evidence::outcome).unwrap_or("unknown");
    let (code, action) = assess(scope, outcome);
    let result = Comparison {
        schema: 1,
        revisions: scope,
        reported_ci: outcome,
        head: evidence.map(|e| e.head.clone()),
        base: evidence.map(|e| e.base.clone()),
        cached_steps: evidence.map_or(0, |e| e.steps.iter().filter(|s| s.cached).count()),
        skipped_checks: evidence.map_or(0, |e| e.skipped.len()),
        deployment: "unknown",
        next_action: action,
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&result).expect("bounded result")
        );
    } else {
        result.render();
    }
    code
}
