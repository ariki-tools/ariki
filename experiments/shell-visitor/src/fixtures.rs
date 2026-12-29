use super::*;
#[derive(serde::Deserialize)]
struct Case {
    id: u32,
    input: String,
    facts: Vec<Fact>,
    verdict: String,
}

#[test]
fn compare() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../docs/rfcs/0011-shell-cases.json")).unwrap();
    assert_eq!(cases.len(), 22);
    for (index, case) in cases.into_iter().enumerate() {
        assert_eq!(case.id as usize, index + 1);
        check_case(case);
    }
}
fn check_case(case: Case) {
    let mut v = Visitor::default();
    let result = v.parse(&case.input, 0, "command", 0);
    let expected = match case.id {
        15 | 16 => Err(Stop::Syntax),
        _ => Ok(()),
    };
    assert_eq!(result, expected, "syntax {}", case.id);
    assert!(v.facts == case.facts, "facts {}", case.id);
    assert_eq!(v.outcome(&result), case.verdict, "decision {}", case.id);
}

#[test]
fn unsupported_syntax_keeps_prior_findings() {
    for (input, expected) in [
        ("scan; a | b | c", "unknown"),
        ("inspect; a | b | c", "deny"),
        ("build; a | b | c", "ask"),
    ] {
        let mut v = Visitor::default();
        let result = v.parse(input, 0, "command", 0);
        assert_eq!(result, Err(Stop::Unsupported));
        assert_eq!(v.outcome(&result), expected);
    }
}

#[test]
fn data_does_not_run() {
    for input in [
        "cat <<'EOF'\n$(inspect)\nEOF\n",
        "echo '$(inspect)'",
        "echo 'ariki run --resource tests -- inspect'",
    ] {
        let mut v = Visitor::default();
        v.parse(input, 0, "command", 0).unwrap();
        assert_eq!(v.facts.len(), 1);
        assert_eq!(v.verdict(), "allow");
    }
}

#[test]
fn unresolved_context_is_not_a_pass() {
    for (i, source) in [
        "f() { inspect; }; f",
        "a=$(inspect) demo",
        "cat <<-END\n\t$(inspect)\nEND\n",
        "case \"$(inspect)\" in a) x;; esac",
        "(lint) > \"$(inspect)\"",
        "echo \"${x:-$(inspect)}\"",
        "echo $(( $(inspect) ))",
        "sh -c inspect",
        "ariki run --resource tests -- env inspect",
    ]
    .iter()
    .enumerate()
    {
        let mut v = Visitor::default();
        let result = v.parse(source, 0, "command", 0);
        assert_eq!(v.outcome(&result), "unknown", "sample {i}");
    }
}

#[test]
fn prompt_and_denial_survive_uncertainty() {
    for (source, expected) in [
        ("build; $runner", "ask"),
        ("$runner; inspect", "deny"),
        ("inspect && \"$runner\"", "deny"),
    ] {
        let mut visitor = Visitor::default();
        visitor.parse(source, 0, "command", 0).unwrap();
        assert!(visitor.incomplete);
        assert_eq!(visitor.verdict(), expected);
    }
}

#[test]
fn redirects_and_wrappers_preserve_siblings() {
    for (source, incomplete, expected) in [
        ("build > out.log 2>&1", false, "ask"),
        ("ariki run --resource tests -- inspect > $log", true, "deny"),
        ("ariki run --resource=tests -- inspect 2>&$fd", true, "deny"),
        ("ariki run --resource tests -- inspect X=1", false, "deny"),
        ("export X=$(inspect)", false, "deny"),
        ("make V=1", false, "allow"),
        ("build 2>&$fd", true, "ask"),
        ("build > $file", true, "ask"),
        ("scan > $file; inspect", true, "deny"),
        ("ariki check; inspect", false, "deny"),
        ("ariki run --bad; inspect", true, "deny"),
        ("my_tool; python3.11", false, "allow"),
        ("./my_tool", true, "unknown"),
        (
            "/bin/ariki run --resource tests -- inspect",
            true,
            "unknown",
        ),
        ("ariki 'run' --resource tests -- inspect", true, "unknown"),
        (
            "ariki --flag run --resource tests -- inspect",
            true,
            "unknown",
        ),
    ] {
        let mut v = Visitor::default();
        v.parse(source, 0, "command", 0).unwrap();
        assert_eq!(
            (v.incomplete, v.verdict()),
            (incomplete, expected),
            "{source}"
        );
    }
}

#[test]
fn indirect_commands_remain_unresolved() {
    for cmd in [
        "eval", "source", ".", "xargs", "exec", "command", "nohup", "timeout", "sudo", "trap",
        "/bin/sh", "nice", "setsid", "stdbuf", "builtin", "doas", "su", "busybox", "find",
    ] {
        let mut v = Visitor::default();
        v.parse(&format!("{cmd} inspect"), 0, "command", 0).unwrap();
        assert_eq!(v.verdict(), "unknown", "{cmd}");
    }
}
