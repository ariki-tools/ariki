use super::*;
use serde_json::json;

fn issue(rule: &str, message: &str, line: usize, code: &str) -> Key {
    let mut lines = vec!["".as_bytes(); line];
    lines[line - 1] = code.as_bytes();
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
    assert!(parse(&report.to_string(), "x.rb", b"", 0).is_err());
    assert!(parse(&report.to_string(), "x.rb", b"", 1).is_err());
    assert!(parse("{}", "x.rb", b"", 0).is_err());
    let clean = json!({"files":[{"path":"x.rb","offenses":[]}],"summary":{"target_file_count":1,"inspected_file_count":1,"offense_count":0}});
    assert!(parse(&clean.to_string(), "x.rb", b"", 0).is_ok());
    assert!(parse(&clean.to_string(), "y.rb", b"", 0).is_err());
    assert!(parse(&clean.to_string(), "x.rb", b"", 1).is_err());
}

#[test]
fn alignment_and_duplicate_locations_follow_the_source() {
    for rule in ["Layout/EndAlignment", "Layout/BlockAlignment"] {
        let shifted = vec![issue(rule, "end at 10, 6 vs if at 8, 4", 10, "end")];
        let old = || vec![issue(rule, "end at 9, 6 vs if at 7, 4", 9, "end")];
        assert!(delta("a.rb", shifted, old()).ok());
        let changed = vec![issue(rule, "end at 10, 8 vs if at 8, 4", 10, "end")];
        assert!(!delta("a.rb", changed, old()).ok());
    }
    let duplicate = |line, msg| vec![issue("Lint/DuplicateMethods", msg, line, "def f")];
    assert!(
        delta(
            "a.rb",
            duplicate(7, "a.rb:3 and a.rb:7"),
            duplicate(6, "a.rb:2 and a.rb:6")
        )
        .ok()
    );
}

#[test]
fn shortening_a_parameter_list_keeps_the_method_identity() {
    let params = |code, message| vec![issue("Metrics/ParameterLists", message, 1, code)];
    let old = || params("def f(a,b,c,d,e,f,g)", "Too many. [7/5]");
    let fixed = |name| params(name, "Too many. [6/5]");
    assert!(delta("a.rb", fixed("def f(a,b,c,d,e,f)"), old()).ok());
    assert!(!delta("a.rb", fixed("def g(a,b,c,d,e,f)"), old()).ok());
}

#[test]
fn excluded_content_need_not_be_utf8() {
    let report = json!({"files":[],"summary":{"target_file_count":0,"inspected_file_count":0,"offense_count":0}});
    assert!(parse(&report.to_string(), "legacy.rb", b"\xff", 0).is_err());
}

#[test]
fn constructors_in_different_classes_cannot_swap_parameter_debt() {
    let first = b"  def initialize(a,b,c,d,e,f,g,h)".as_slice();
    let second = b"    def initialize(a,b,c,d,e,f,g)".as_slice();
    let lines = [first, second];
    let rule = "Metrics/ParameterLists";
    assert_eq!(signature::anchor(rule, first, &lines), first);
    assert_eq!(signature::anchor(rule, second, &lines), second);
}

#[test]
fn fixes_cannot_pay_for_the_same_line_in_another_method() {
    let mut first = issue("Style/Example", "check", 4, "same");
    first.owner = "first".into();
    let mut second = issue("Style/Example", "check", 9, "same");
    second.owner = "second".into();
    assert!(!delta("a.rb", vec![second], vec![first]).ok());
}

#[test]
fn same_line_declarations_use_the_enclosing_columns() {
    let spans = vec![
        ((1, 1), (12, 3), "module".into()),
        ((1, 10), (1, 24), "first".into()),
        ((1, 26), (1, 43), "second".into()),
    ];
    assert_eq!(scope::owner(&spans, (1, 9)), "module");
    assert_eq!(scope::owner(&spans, (1, 10)), "first");
    assert_eq!(scope::owner(&spans, (1, 30)), "second");
    assert_eq!(scope::owner(&spans, (14, 1)), "[]");
}
