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
