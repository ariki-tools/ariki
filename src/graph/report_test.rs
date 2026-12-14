use super::*;

fn caller(line: usize) -> Caller {
    Caller {
        file: "b.py".into(),
        line,
        within: (line == 1).then(|| "main".to_string()),
        calls: vec![],
    }
}

fn effect(kind: Kind, calls: usize) -> Effect {
    Effect {
        name: "parse".into(),
        kind,
        at: "a.py:3".into(),
        callers: (1..=calls).map(caller).collect(),
        common: false,
    }
}

#[test]
fn each_effect_names_its_calls_up_to_the_limit() {
    let lines = describe(&[effect(Kind::Signature, 1)], 5);
    assert_eq!(
        lines,
        [
            "`parse` changed its signature (a.py:3); 1 call the change did not touch:",
            "  b.py:1 in main"
        ]
    );
    let lines = describe(&[effect(Kind::Removed, 7)], 5);
    assert_eq!(
        lines[0],
        "`parse` was removed (a.py:3), yet 7 calls remain:"
    );
    assert_eq!(lines[2], "  b.py:2");
    assert_eq!(lines.last().unwrap(), "  … 2 more");
    assert_eq!(lines.len(), 7);
}

#[test]
fn a_common_name_points_to_the_full_list() {
    let lines = describe(&[effect(Kind::Removed, MANY + 1)], 5);
    assert_eq!(lines[1], "  list them with `ariki graph callers parse`");
    assert_eq!(lines.len(), 2);
}

#[test]
fn a_name_too_common_to_follow_says_so() {
    let mut e = effect(Kind::Signature, 0);
    e.common = true;
    let lines = describe(&[e], 5);
    assert_eq!(
        lines[0],
        "`parse` changed its signature (a.py:3); more than 200 files name it, too many to follow:"
    );
    assert_eq!(lines[1], "  list them with `ariki graph callers parse`");
}

#[test]
fn a_caller_known_only_by_its_file_is_named_by_it() {
    let mut c = caller(3);
    c.line = 0;
    assert_eq!(caller_line(&c), "b.py");
    c.calls = vec!["a.parse".into()];
    assert_eq!(caller_line(&c), "b.py (a.parse)");
}
