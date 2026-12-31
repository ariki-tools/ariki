use super::*;

#[test]
fn errors_precede_metrics_and_warnings_do_not_hide_verdicts() {
    let failure = |text: &str| {
        failure_reason(&Output {
            code: 1,
            text: text.into(),
        })
    };
    assert_eq!(
        failure("error: over budget\ncontext files:3 tokens:200"),
        "error: over budget"
    );
    assert_eq!(failure("warning: shallow\nverdict"), "verdict");
    assert_eq!(failure(""), "exit 1");
}

#[cfg(unix)]
#[test]
fn a_failed_tool_keeps_its_diagnostic_across_separate_streams() {
    let script = "echo 'error: over budget' >&2; echo 'context files:3 tokens:200'; exit 1";
    let output = run_data(&["sh", "-c", script], Path::new("."), None, 5);
    assert_eq!(output.code, 1);
    assert_eq!(failure_reason(&output), "error: over budget");
}

#[test]
fn observations_isolate_failures_and_omit_inapplicable_checks() {
    let mut rows = Observations::default();
    let mut findings = Findings::default();
    rows.check(&mut findings, "km", "score", |res| {
        res.fail("private diagnostic".to_string());
        true
    });
    rows.check(&mut findings, "km", "dups", |_| true);
    rows.check(&mut findings, "rubocop", "progressive_lint", |_| false);
    for check in ["first", "second"] {
        rows.check(&mut findings, "example", check, |res| {
            res.unavailable.insert("example");
            true
        });
    }
    let data = serde_json::json!(rows);
    assert_eq!(data.as_array().unwrap().len(), 4);
    assert_eq!(data[0]["status"], "failed");
    assert_eq!(data[1]["status"], "passed");
    assert_eq!(data[2]["status"], "unavailable");
    assert_eq!(data[3]["status"], "unavailable");
    assert_eq!(findings.unavailable.len(), 1);
    assert!(data[1]["duration_ms"].is_u64());
    assert!(!data.to_string().contains("private diagnostic"));
    assert_eq!(findings.problems.len(), 1);
}

#[test]
fn setup_failure_is_visible_before_applicability_is_known() {
    let mut rows = Observations::default();
    let mut findings = Findings::default();
    rows.check(&mut findings, "km", "progressive_files", |res| {
        res.fail("checkout inspection failed".into());
        false
    });
    let data = serde_json::json!(rows);
    assert_eq!(data[0]["check"], "progressive_files");
    assert_eq!(data[0]["status"], "failed");
    assert!(!findings.ok());
}
