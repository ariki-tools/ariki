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

fn checkout(dir: &Path, name: &str, home: &Path) -> std::path::PathBuf {
    let path = dir.join(name);
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .arg(&path)
            .envs([("HOME", home)])
            .status()
            .unwrap()
            .success()
    );
    path
}

#[test]
fn compare_only_selected_checkouts_without_disclosing_identifiers() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let first = checkout(&base, "private=a/demo", data.path());
    checkout(&base, "private=b/demo", data.path());
    let query = |args: &[&str]| stats(&base, data.path(), args);
    let selections = [
        "--checkout",
        "Web=private=b/demo",
        "--checkout",
        "Api=private=a/demo",
    ];
    let missing = query(&selections);
    assert!(!missing.status.success());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("ariki.db"));
    assert!(!data.path().join("ariki.db").exists());
    report(query(&["--json"]));
    let db = Connection::open(data.path().join("ariki.db")).unwrap();
    seed(&db, "sensitive", first.to_str(), 0, 11);
    seed(&db, "old", first.to_str(), 9 * 86400, 50);
    seed(&db, "unrelated", base.to_str(), 0, 80);
    let out = report(query(&[&selections[..], &["--json"]].concat()));
    assert_eq!(out["schema_version"], 1);
    let rows = out["checkouts"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["alias"], "Web");
    assert_eq!(rows[0]["events"], 0);
    assert_eq!(rows[0]["duration_ms"], json!({"n":0,"p50":null,"p95":null}));
    assert_eq!(rows[1]["alias"], "Api");
    assert_eq!(rows[1]["git_events"], 1);
    assert_eq!(rows[1]["decisions"]["fail"], 1);
    let text = query(&selections);
    assert!(text.status.success());
    let display = String::from_utf8(text.stdout).unwrap();
    assert!(display.contains("p95 11 ms"));
    for secret in ["private=", "sensitive", "sessions", "example"] {
        assert!(!display.contains(secret) && !out.to_string().contains(secret));
    }
}

#[test]
fn invalid_selection_never_falls_back_to_global_history() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = checkout(dir.path(), "private-root", data.path());
    std::fs::create_dir(root.join("private-sub")).unwrap();
    std::os::unix::fs::symlink(&root, dir.path().join("private-link")).unwrap();
    checkout(dir.path(), "private-other", data.path());
    report(stats(&root, data.path(), &["--json"]));
    for extra in [
        "bad.label=../private-other",
        "B=private-sub",
        "C=../private-link",
        "A=../private-other",
        "D=",
        "private-invalid",
        "E=private-missing",
    ] {
        let out = stats(
            &root,
            data.path(),
            &["--checkout", "A=.", "--checkout", extra, "--json"],
        );
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("private-"));
    }
    let conflict = stats(
        &root,
        data.path(),
        &["--current-checkout", "--checkout", "A=."],
    );
    assert!(!conflict.status.success());
}

#[test]
fn linked_worktree_activity_stays_separate() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = checkout(dir.path(), "base", data.path());
    assert!(
        Command::new("git")
            .args([
                "worktree",
                "add",
                "-q",
                "--orphan",
                "-b",
                "topic",
                "../linked"
            ])
            .current_dir(&root)
            .envs([("HOME", data.path())])
            .status()
            .unwrap()
            .success()
    );
    report(stats(&root, data.path(), &["--json"]));
    let db = Connection::open(data.path().join("ariki.db")).unwrap();
    let linked = dir.path().join("linked").canonicalize().unwrap();
    seed(&db, "topic", linked.to_str(), 0, 12);
    let out = report(stats(
        &root,
        data.path(),
        &[
            "--checkout",
            "main=.",
            "--checkout",
            "topic=../linked",
            "--json",
        ],
    ));
    assert_eq!(out["checkouts"][0]["events"], 0);
    assert_eq!(out["checkouts"][1]["events"], 1);
}

#[test]
fn wal_errors_explain_why_comparison_is_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = checkout(dir.path(), "private-root", data.path());
    report(stats(&root, data.path(), &["--json"]));
    let db = Connection::open(data.path().join("ariki.db")).unwrap();
    db.execute_batch("PRAGMA journal_mode=WAL").unwrap();
    drop(db);
    for args in [
        &["--checkout", "Demo=.", "--json"][..],
        &["--git-phases", "--checkout", "Demo=.", "--json"],
    ] {
        let out = stats(&root, data.path(), args);
        assert!(!out.status.success() && out.stdout.is_empty());
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains("WAL") && !error.contains("private-root"));
        for suffix in ["-wal", "-shm"] {
            assert!(!data.path().join(format!("ariki.db{suffix}")).exists());
        }
    }
}

fn phase_history(db: &Connection, root: &Path, sibling: &Path) {
    db.execute(
        "INSERT INTO events(ts, repo, agent, event, decision, detail)
         VALUES (1699395199.75, ?1, 'git', 'pre-push', 'ok', NULL),
                (1699395200, ?1, 'git', 'pre-commit', 'ok', 'private-detail'),
                (1699395200.5, ?1, 'git', 'commit-msg', 'fail', NULL),
                (1699395201, ?1, 'git', 'private-event', NULL, NULL),
                (1699395202, ?1, 'git', 'pre-commit', 'private-decision', NULL),
                (1699395203, ?1, 'codex', 'pre-commit', 'ok', NULL),
                (1699999999.75, ?1, 'git', 'pre-push', 'fail', NULL),
                (1700000000, ?1, 'git', 'pre-push', 'ok', NULL),
                (1699999999.75, ?2, 'git', 'pre-push', 'ok', NULL)",
        params![root.to_str(), sibling.to_str()],
    )
    .unwrap();
}

#[test]
fn git_phases_bound_fractional_events_and_keep_only_public_labels() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let first = checkout(&base, "private-one/demo", data.path());
    let second = checkout(&base, "private-two/demo", data.path());
    let query = |args: &[&str]| stats(&base, data.path(), args);
    report(query(&["--json"]));
    let db = Connection::open(data.path().join("ariki.db")).unwrap();
    phase_history(&db, &first, &second);
    let args = [
        "--git-phases",
        "--checkout",
        "Web=private-one/demo",
        "--checkout",
        "Api=private-two/demo",
        "--days",
        "7",
        "--until",
        "1700000000",
    ];
    let output = query(&[&args[..], &["--json"]].concat());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private-"));
    let out = report(output);
    let zero = json!({"ok":0,"fail":0,"unknown":0});
    assert_eq!(
        out,
        json!({
            "schema_version":1, "days":7, "since":1699395200, "until":1700000000,
            "checkouts":[
                {"alias":"Web","git_events":5,"git_by_event":{
                    "pre-commit":{"ok":1,"fail":0,"unknown":1},
                    "commit-msg":{"ok":0,"fail":1,"unknown":0},
                    "pre-push":{"ok":0,"fail":1,"unknown":0},
                    "other":{"ok":0,"fail":0,"unknown":1}
                }},
                {"alias":"Api","git_events":1,"git_by_event":{
                    "pre-commit":zero,"commit-msg":zero,
                    "pre-push":{"ok":1,"fail":0,"unknown":0},"other":zero
                }}
            ]
        })
    );
    let human = query(&args);
    assert!(human.status.success());
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(text.contains("Web") && text.contains("Api"));
    assert!(
        !text.contains("private-") && !String::from_utf8_lossy(&human.stderr).contains("private-")
    );
}

#[test]
fn git_phases_distinguish_missing_history_from_an_empty_window() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = checkout(dir.path(), "private-root", data.path());
    let query = |args: &[&str]| stats(&root, data.path(), args);
    let args = ["--git-phases", "--checkout", "Demo=.", "--json"];
    let missing = query(&args);
    assert!(!missing.status.success() && missing.stdout.is_empty());
    assert!(!data.path().join("ariki.db").exists());
    report(query(&["--json"]));
    let legacy = report(query(&args[1..]));
    assert!(legacy["checkouts"][0].get("git_by_event").is_none());
    assert_eq!(legacy["checkouts"][0]["events"], 0);
    let now = || std::time::UNIX_EPOCH.elapsed().unwrap().as_secs();
    let before = now();
    let empty = report(query(&args));
    let until = empty["until"].as_u64().unwrap();
    assert!((before..=now()).contains(&until));
    assert_eq!(empty["days"], 7);
    assert_eq!(empty["since"], until - 7 * 86400);
    assert_eq!(empty["checkouts"][0]["git_events"], 0);
    let human = query(&args[..3]);
    assert!(human.status.success());
    assert!(String::from_utf8_lossy(&human.stdout).contains("No recorded Git events"));
}

#[test]
fn git_phase_flags_require_explicit_checkouts_and_valid_windows() {
    let dir = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let root = checkout(dir.path(), "demo", data.path());
    report(stats(&root, data.path(), &["--json"]));
    for args in [
        &["--git-phases"][..],
        &["--git-phases", "--current-checkout"],
        &["--until", "1700000000", "--checkout", "Demo=."],
        &["--git-phases", "--checkout", "Demo=.", "--days", "0"],
        &["--git-phases", "--checkout", "Demo=.", "--until", "1.5"],
    ] {
        let out = stats(&root, data.path(), args);
        assert!(!out.status.success() && out.stdout.is_empty(), "{args:?}");
    }
}
