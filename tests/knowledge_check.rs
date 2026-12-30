use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn run(input: &[u8], exit: i32, flags: &[&str]) -> String {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join(".ariki.toml"), "private_marker = [").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ariki"))
        .args(["knowledge", "check"])
        .args(flags)
        .current_dir(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(exit));
    assert!(out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("private_marker"));
    assert!(!root.path().join("unexpected").exists());
    String::from_utf8(out.stdout).unwrap()
}

fn check(input: &[u8], exit: i32) -> Value {
    serde_json::from_str(&run(input, exit, &["--json"])).unwrap()
}

fn table() -> String {
    let mut text = String::from("Guide\n\n| Rule | Decision | Example |\n|:---|---|---:|\n");
    for (code, decision) in ariki::guard::decisions() {
        text.push_str(&format!(
            "| `{code}` | **{}** | touch unexpected |\n",
            decision.as_str()
        ));
    }
    text
}

#[test]
fn complete_table_matches_without_running_examples() {
    let guide = table() + "\n```\n| guard.sudo | deny | Example |\n```";
    let report = check(guide.replace('\n', "\r\n").as_bytes(), 0);
    assert_eq!(report["status"], "pass");
    assert_eq!(report["expected_rules"], 13);
    assert_eq!(report["schema"], 1);
    assert_eq!(report["next_action"], "review_examples");
}

#[test]
fn report_points_to_conflicts_and_limits_unknown_input() {
    let text = table()
        .replace("guard.sudo` | **ask**", "guard.sudo` | **deny**")
        .replace("guard.system", "guard.private_marker")
        + "| guard.no-verify | deny | duplicate |\n"
        + &"| guard.private_marker | ask | text |\n".repeat(100);
    let report = check(text.as_bytes(), 1);
    let findings = report["findings"].as_array().unwrap();
    assert_eq!(findings.len(), 4);
    for kind in ["wrong_decision", "duplicate", "missing", "unknown_rule"] {
        assert!(findings.iter().any(|f| f["kind"] == kind));
    }
    let wrong = findings.iter().find(|f| f["code"] == "guard.sudo").unwrap();
    assert_eq!(wrong["expected"], "ask");
    assert_eq!(
        wrong["line"],
        text.lines().position(|s| s.contains("guard.sudo")).unwrap() + 1
    );
}

#[test]
fn incomplete_input_cannot_pass() {
    for text in [
        String::new(),
        format!("Intro <!--\n{}-->", table()),
        format!("```md\n{}```", table()),
        table().replace("Rule | Decision", "Rule"),
        table().replace("**ask**", "private_marker"),
    ] {
        assert_eq!(check(text.as_bytes(), 2)["status"], "incomplete");
    }
    assert_eq!(check(&[255], 2)["reason"], "unreadable_input");
    let mut input = table().into_bytes();
    input.resize(256 * 1024, b'\n');
    assert_eq!(check(&input, 0)["status"], "pass");
    input.push(b' ');
    assert_eq!(check(&input, 2)["reason"], "input_too_large");
}

#[test]
fn ambiguous_first_table_and_split_utf8_are_incomplete() {
    let both = format!(
        "  | ID | Decision | Example |\n  |---|---|---|\n  | guard.sudo | deny | wrong |\n\n{}",
        table()
    );
    assert_eq!(check(both.as_bytes(), 2)["reason"], "invalid_header");
    let input = " ".repeat(256 * 1024) + "ñ";
    assert_eq!(check(input.as_bytes(), 2)["reason"], "input_too_large");
}

#[test]
fn readable_reports_cover_every_outcome() {
    assert!(run(table().as_bytes(), 0, &[]).contains("decisions match"));
    let bad = table().replace("guard.sudo", "guard.private_marker");
    assert!(run(bad.as_bytes(), 1, &[]).contains("missing guard.sudo"));
    assert!(run(b"private_marker", 2, &[]).contains("UTF-8"));
}

#[test]
fn descriptions_require_escaped_pipes() {
    let sample = table().replace("touch unexpected", r"left \| right");
    assert_eq!(check(sample.as_bytes(), 0)["status"], "pass");
    let trailing = table().replace("touch unexpected", r"example\");
    assert_eq!(check(trailing.as_bytes(), 0)["status"], "pass");
    let unclosed = trailing.replace(r"\ |", r"\|");
    assert_eq!(check(unclosed.as_bytes(), 2)["reason"], "invalid_row");
    for extra in ["left | right", r"left \\| right"] {
        let malformed = table().replace("touch unexpected", extra);
        assert_eq!(check(malformed.as_bytes(), 2)["reason"], "invalid_row");
    }
}

#[test]
fn both_published_references_match_the_binary() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for locale in ["docs", "es/docs"] {
        let path = root
            .join("site/src/content/docs")
            .join(locale)
            .join("reference/guard-rules.md");
        let guide = std::fs::read(path).unwrap();
        assert_eq!(check(&guide, 0)["status"], "pass");
    }
}
