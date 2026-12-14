use super::*;
use crate::graph::fixture;
use crate::graph::scan::Def;

fn def(name: &str) -> Def {
    Def {
        name: name.into(),
        file: "a.py".into(),
        start: 1,
        end: 3,
        signature: String::new(),
    }
}

fn change(name: &str, kind: Kind) -> Altered {
    Altered {
        name: name.into(),
        kind,
        at: "a.py:1".into(),
    }
}

#[test]
fn only_a_name_defined_once_is_followed() {
    let wide = Scan {
        defs: vec![def("grow"), def("twice"), def("twice")],
        calls: vec![],
    };
    assert!(followable(&wide, &change("grow", Kind::Signature)));
    assert!(!followable(&wide, &change("twice", Kind::Signature)));
    assert!(!followable(&wide, &change("grow", Kind::Removed)), "moved");
    assert!(followable(&wide, &change("gone", Kind::Removed)));
}

const LIB: &str = "def parse(x):\n    return x\n\ndef helper():\n    return 1\n";
const APP: &str = "from lib import parse\n\ndef main():\n    return parse(1)\n";
const TOOL: &str = "from lib import parse, helper\n\ndef run():\n    return parse(2) + helper()\n";

fn effects(after: &[(&str, &str)]) -> Vec<Effect> {
    let before = [("lib.py", LIB), ("app.py", APP), ("tool.py", TOOL)];
    let dir = fixture::changed(&before, after);
    crate::graph::impact(dir.path(), "HEAD", &fixture::names(after))
}

#[test]
fn a_new_signature_reports_the_calls_the_change_left() {
    if !available() {
        return;
    }
    let lib = LIB.replace("def parse(x):", "def parse(x, strict):");
    let app = APP.replace("parse(1)", "parse(1, True)");
    let found = effects(&[("lib.py", &lib), ("app.py", &app)]);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].kind, found[0].at.as_str()),
        (Kind::Signature, "lib.py:1")
    );
    let callers: Vec<(&str, usize)> = found[0]
        .callers
        .iter()
        .map(|c| (c.file.as_str(), c.line))
        .collect();
    assert_eq!(callers, [("tool.py", 4)]);
}

/// What name matching alone finds, without kimün.
fn by_names(after: &[(&str, &str)]) -> Vec<Effect> {
    let before = [("lib.py", LIB), ("app.py", APP), ("tool.py", TOOL)];
    let dir = fixture::changed(&before, after);
    by_name(dir.path(), "HEAD", &fixture::names(after))
}

#[test]
fn name_matching_reports_a_removed_function_unless_it_is_defined_elsewhere() {
    if !available() {
        return;
    }
    let lib = LIB.replace("def helper():\n    return 1\n", "");
    let removed = by_names(&[("lib.py", &lib)]);
    assert_eq!(
        (removed[0].name.as_str(), removed[0].kind),
        ("helper", Kind::Removed)
    );
    let moved = by_names(&[
        ("lib.py", &lib),
        ("util.py", "def helper():\n    return 1\n"),
    ]);
    assert!(moved.is_empty(), "a name defined elsewhere looks moved");
}

#[test]
fn a_body_change_or_a_name_defined_twice_reaches_nothing() {
    if !available() {
        return;
    }
    assert!(effects(&[("lib.py", &LIB.replace("return x", "return x * 2"))]).is_empty());
    let resigned = LIB.replace("def parse(x):", "def parse(x, strict):");
    let twice = format!("{resigned}\ndef parse(x, y):\n    return y\n");
    assert!(effects(&[("lib.py", &twice)]).is_empty());
}
