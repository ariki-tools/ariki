use serde_json::Value;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};
const HEADER: &str = "| ID | Action | Notes |\n|---|---|---|\n";
const BASE: &str =
    "| `cache.miss` | **retry** | private_marker |\n| E-2 | stop | touch unexpected |\n";

fn run(reference: &str, candidate: &str, exit: i32, json: bool) -> String {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("private_marker.md");
    match reference {
        "symlink" => std::os::unix::fs::symlink("source.md", &file).unwrap(),
        "directory" => fs::create_dir(&file).unwrap(),
        "missing" => (),
        _ => fs::write(&file, reference).unwrap(),
    }
    fs::write(root.path().join("source.md"), format!("{HEADER}{BASE}")).unwrap();
    fs::write(root.path().join(".ariki.toml"), "invalid = [").unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_ariki"));
    cmd.current_dir(root.path())
        .args(["knowledge", "check", "--against"])
        .arg(file);
    if json {
        cmd.arg("--json");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(candidate.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(exit));
    assert!(out.stderr.is_empty());
    assert!(!root.path().join("unexpected").exists());
    let text = String::from_utf8(out.stdout).unwrap();
    for secret in ["private_marker", "cache.miss", "E-2", "unexpected command"] {
        assert!(!text.contains(secret));
    }
    text
}

fn check(reference: &str, candidate: &str, exit: i32) -> Value {
    let text = run(reference, candidate, exit, true);
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["schema"], 1);
    assert_eq!(v["scope"], "reference_table");
    v
}

#[test]
fn reordered_translation_can_match() {
    let translated = "| Código | Acción | Ayuda |\r\n|---|---|---|\r\n| E-2 | stop | Detente |\r\n| cache.miss | retry | Reintenta |\r\n";
    let report = check(&format!("{HEADER}{BASE}"), translated, 0);
    assert_eq!(report["status"], "pass");
    assert_eq!(report["expected_rows"], 2);
    assert_eq!(report["total_findings"], 0);
}

#[test]
fn compare_by_exact_id_report_only_locations() {
    let source = format!("{HEADER}{BASE}");
    let candidate = format!(
        "Title\n{HEADER}| E-2 | Stop | private_marker |\n| E-2 | stop | duplicate |\n| private_marker | stop | unexpected command |\n"
    );
    let result = check(&source, &candidate, 1);
    assert_eq!(result["status"], "mismatch");
    assert_eq!(
        result["findings"],
        serde_json::json!([
          {"kind":"wrong_value","reference_line":4,"line":4},
          {"kind":"duplicate","reference_line":4,"line":5},
          {"kind":"unexpected","reference_line":null,"line":6},
          {"kind":"missing","reference_line":3,"line":null}
        ])
    );
    let human = run(&source, &candidate, 1, false);
    assert!(
        human.contains("Line 4")
            && human.contains("reference line 4")
            && human.contains("repeated ID")
    );
}

#[test]
fn incomplete_evidence_is_never_a_pass() {
    let valid = format!("{HEADER}{BASE}");
    for reference in ["symlink", "missing", "directory", "", &"a".repeat(262145)] {
        assert_eq!(check(reference, "", 2)["source"], "reference");
    }
    assert_eq!(
        check(&format!("{valid}{BASE}"), "", 2)["reason"],
        "duplicate_id"
    );
    for bad in [
        "<!--",
        "```",
        &valid.replace("stop", "two words"),
        &valid.replace("E-2", "$HOME"),
    ] {
        assert_eq!(check(&valid, bad, 2)["source"], "candidate");
    }
}

#[test]
fn report_is_bounded() {
    let candidate = format!("{HEADER}{}", BASE.repeat(30));
    let report = check(&format!("{HEADER}{BASE}"), &candidate, 1);
    assert_eq!(report["total_findings"], 58);
    assert_eq!(report["findings"].as_array().unwrap().len(), 25);
    assert_eq!(report["truncated"], true);
}

#[test]
fn header_only_is_incomplete_on_either_side() {
    let valid = format!("{HEADER}{BASE}");
    for (a, b, source) in [
        (HEADER, HEADER, "reference"),
        (&valid[..], HEADER, "candidate"),
    ] {
        let report = check(a, b, 2);
        assert_eq!(report["source"], source);
        assert_eq!(report["reason"], "no_rows");
        assert!(run(a, b, 2, false).contains("at least one data row"));
    }
    assert!(run("missing", "", 2, false).contains("readable regular file"));
}
