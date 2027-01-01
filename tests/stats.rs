//! The checkout filter applies before aggregation, including spend and latency.
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use std::path::Path;
use std::process::{Command, Output};

fn stats(dir: &Path, data: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ariki"))
        .arg("stats")
        .args(args)
        .current_dir(dir)
        .env("HOME", data)
        .env("ARIKI_DATA_DIR", data)
        .env(
            "GIT_CEILING_DIRECTORIES",
            dir.parent().unwrap().parent().unwrap(),
        )
        .output()
        .unwrap()
}

fn report(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

fn seed(db: &Connection, id: &str, repo: Option<&str>, age: u32, ms: i64) {
    db.execute(
        "INSERT INTO events(ts,agent,event,decision,rule,duration_ms,repo)
         VALUES (unixepoch()-?1, 'git','pre-commit','fail',?2,?3,?4)",
        params![age, id, ms, repo],
    )
    .unwrap();
    db.execute(
        "INSERT INTO sessions(updated,session,agent,model,repo,cost_usd,lines_added)
         VALUES (unixepoch()-?1, ?2,'claude','example',?3,1.5,100)",
        params![age, id, repo],
    )
    .unwrap();
}

#[test]
fn checkout_is_exact_for_events_rules_and_sessions() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap().join("demo_%'s");
    let sub = root.join("src");
    std::fs::create_dir_all(&sub).unwrap();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .env("HOME", data.path())
            .status()
            .unwrap()
            .success()
    );
    let query = |args: &[&str]| stats(&sub, data.path(), args);
    let args = ["--current-checkout", "--days", "1", "--json"];
    let empty = report(query(&args));
    assert_eq!(empty["events"], json!({}));
    let db = Connection::open(data.path().join("ariki.db")).unwrap();
    seed(&db, "local", root.to_str(), 0, 10);
    seed(&db, "older", root.to_str(), 2 * 86400, 200);
    seed(&db, "other", Some("/separate/demo_%'s"), 0, 300);
    seed(&db, "nested", sub.to_str(), 0, 400);
    seed(&db, "absent", Some(""), 0, 500);
    let all = report(query(&["--json"]));
    assert_eq!(all["events"]["git:pre-commit"]["count"], 5);
    assert_eq!(all["sessions"].as_array().unwrap().len(), 4);
    seed(&db, "legacy", None, 0, 600);
    let one = report(query(&args));
    assert_eq!(one["events"]["git:pre-commit"]["count"], 1);
    assert_eq!(one["events"]["git:pre-commit"]["p95_ms"], 10);
    assert_eq!(one["rules"], json!([["local", 1]]));
    assert_eq!(one["sessions"].as_array().unwrap().len(), 1);
    assert_eq!(one["sessions"][0]["cost_usd"], 1.5);
    assert!(!one.to_string().contains(root.to_str().unwrap()));
    let output = query(&["--current-checkout", "--days", "1"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("local") && !text.contains("other"));
}

#[test]
fn missing_checkout_never_falls_back_to_global_history() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let query = |args: &[&str]| stats(dir.path(), data.path(), args);
    assert!(query(&["--json"]).status.success());
    let result = query(&["--current-checkout", "--json"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("git repository"));
}

#[test]
fn trimmed_root_cannot_select_a_sibling() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = dir.path().join("example ");
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .arg(&root)
            .current_dir(dir.path())
            .env("HOME", data.path())
            .status()
            .unwrap()
            .success()
    );
    let result = stats(&root, data.path(), &["--current-checkout", "--json"]);
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
}
