use super::*;
use crate::ci::{Report, json_report};

#[test]
fn missing_km_keeps_priority_without_hiding_scanners_or_renumbering_tasks() {
    let mut cfg = Config::default();
    cfg.ci.steps = vec!["private command".into()];
    let mut res = Findings::default();
    res.unavailable
        .extend(["trivy", "cargo-deny", "km", "trivy"]);
    let mut steps = results(res, 1.5);
    steps.push(Step {
        name: cfg.ci.steps[0].clone(),
        outcome: Outcome::Passed,
        seconds: 0.1,
    });
    let report = Report {
        base: "base".into(),
        head: "head".into(),
        cached: false,
        steps,
    };
    assert!(!report.ok() && !report.failed());
    let value = json_report(&report, &cfg);
    let rows = value["steps"].as_array().unwrap();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["tool"], "km");
    assert_eq!(rows[0]["seconds"], 1.5);
    assert_eq!(rows[1]["name"], "health.cargo-deny");
    assert_eq!(rows[2]["name"], "health.trivy");
    assert_eq!(rows[2]["seconds"], 0.0);
    assert_eq!(rows[3]["name"], "ci.steps[0]");
    assert!(!value.to_string().contains("private command"));
}
