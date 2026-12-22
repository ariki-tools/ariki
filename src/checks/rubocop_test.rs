use super::*;
use serde_json::json;

fn issue(rule: &str, message: &str, line: usize, code: &str) -> Key {
    let mut lines = vec![""; line];
    lines[line - 1] = code;
    Offense {
        cop_name: rule.into(),
        severity: "convention".into(),
        message: message.into(),
        location: Location {
            start_line: line,
            start_column: 1,
        },
    }
    .key(&lines)
    .unwrap()
}

#[test]
fn shifting_a_finding_does_not_buy_another_one() {
    let old = || vec![issue("Style/Example", "check", 1, "x")];
    let moved = || issue("Style/Example", "check", 4, "x");
    assert!(delta("a.rb", vec![moved()], old()).ok());
    let extra = delta("a.rb", vec![moved(), moved()], old());
    assert_eq!(extra.problems.len(), 1);
    for changed in [
        issue("Style/Other", "check", 4, "x"),
        issue("Style/Example", "other", 4, "x"),
        issue("Style/Example", "check", 4, "y"),
    ] {
        assert!(!delta("a.rb", vec![changed], old()).ok());
    }
}

#[test]
fn method_metrics_can_improve_but_not_spread_or_worsen() {
    let measured = |msg, code| vec![issue("Metrics/AbcSize", msg, 1, code)];
    let old = || measured("Too high. [<2, 30, 1> 30.08/17]", "def run");
    let smaller = "Too high. [<2, 22, 1> 22.11/17]";
    assert!(delta("a.rb", measured(smaller, "def run"), old()).ok());
    assert!(!delta("a.rb", old(), measured(smaller, "def run")).ok());
    assert!(!delta("a.rb", measured(smaller, "def new"), old()).ok());
    assert!(!delta("a.rb", measured("Too high. [21/18]", "def run"), old()).ok());
}

#[test]
fn references_must_move_with_the_call() {
    let call = |line, msg| {
        vec![issue(
            "Layout/MultilineMethodCallIndentation",
            msg,
            line,
            ".sort",
        )]
    };
    let old = || call(4, "Align on line 3.");
    assert!(delta("a.rb", call(8, "Align on line 7."), old()).ok());
    assert!(!delta("a.rb", call(8, "Align on line 5."), old()).ok());
}

#[test]
fn syntax_errors_are_never_inherited() {
    let bad = || vec![issue("Lint/Syntax", "unexpected token", 1, "def")];
    assert!(!delta("a.rb", bad(), bad()).ok());
}

#[test]
fn distinguish_excluded_files_from_broken_reports() {
    let report = json!({"files": [], "summary": {"target_file_count":0,"inspected_file_count":0,"offense_count":0}});
    assert!(
        parse(&report.to_string(), "x.rb", "", 0)
            .unwrap()
            .is_empty()
    );
    assert!(parse(&report.to_string(), "x.rb", "", 1).is_err());
    assert!(parse("{}", "x.rb", "", 0).is_err());
    let clean = json!({"files":[{"path":"x.rb","offenses":[]}],"summary":{"target_file_count":1,"inspected_file_count":1,"offense_count":0}});
    assert!(parse(&clean.to_string(), "x.rb", "", 0).is_ok());
    assert!(parse(&clean.to_string(), "y.rb", "", 0).is_err());
    assert!(parse(&clean.to_string(), "x.rb", "", 1).is_err());
}
