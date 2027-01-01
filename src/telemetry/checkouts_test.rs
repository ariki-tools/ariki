use super::*;
use crate::telemetry::storage;
use tempfile::tempdir;

fn selection() -> Vec<(String, String)> {
    [
        ("second", "/two/demo"),
        ("empty", "/empty"),
        ("first", "/one/demo_%'s"),
    ]
    .into_iter()
    .map(|(name, path)| (name.into(), path.into()))
    .collect()
}

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(super::super::SCHEMA).unwrap();
    db
}

#[test]
fn exact_paths_in_input_order_and_no_raw_values() {
    let db = database();
    db.execute_batch(
        "INSERT INTO events(ts,repo,agent,decision,duration_ms,session,detail) VALUES
        (unixepoch(),'/one/demo_%''s','git','fail',10,'hidden','hidden'),
        (unixepoch(),'/one/demo_%''s','codex','ask',20,NULL,NULL),
        (unixepoch(),'/one/demo_%''s','hidden','hidden',NULL,NULL,NULL),
        (unixepoch(),'/two/demo','cursor','deny',0,NULL,NULL),
        (unixepoch(),'/two/demo',NULL,NULL,-1,NULL,NULL),
        (unixepoch(),'/two/demo','agy','allow','bad',NULL,NULL),
        (unixepoch(),'/two/demo/nested','git','ok',1,NULL,NULL),
        (unixepoch(),'/TWO/demo','git','ok',1,NULL,NULL),
        (unixepoch(),NULL,'git','ok',1,NULL,NULL),
        (unixepoch(),'/one/demo123''s','git','ok',1,NULL,NULL),
        (unixepoch()-172800,'/two/demo','git','ok',1,NULL,NULL)",
    )
    .unwrap();
    let stats = collect(&db, 1, &selection()).unwrap();
    let output = serde_json::to_value(&stats).unwrap();
    assert_eq!(output["schema_version"], 1);
    assert_eq!(output["days"], 1);
    let rows = &output["checkouts"];
    assert_eq!(rows[0]["alias"], "second");
    assert_eq!(rows[0]["events"], 3);
    assert_eq!(
        rows[0]["duration_ms"],
        serde_json::json!({"n":0,"p50":null,"p95":null})
    );
    assert_eq!(rows[1]["alias"], "empty");
    assert_eq!(rows[1]["events"], 0);
    assert_eq!(rows[2]["alias"], "first");
    for key in ["git_events", "agent_events", "other_events"] {
        assert_eq!(rows[2][key], 1);
    }
    for key in ["fail", "ask", "other"] {
        assert_eq!(rows[2]["decisions"][key], 1);
    }
    let text = render_checkouts(&stats);
    assert!(text.contains("p50 20 ms, p95 20 ms"));
    for secret in [
        "hidden",
        "demo",
        "codex",
        "samples\":",
        "session",
        "cost",
        "model",
    ] {
        assert!(!output.to_string().contains(secret) && !text.contains(secret));
    }
}

#[test]
fn repeated_durations_keep_sample_weights() {
    let db = database();
    for ms in [10; 19].into_iter().chain([250]) {
        db.execute("INSERT INTO events(ts,repo,decision,duration_ms) VALUES(unixepoch(),'/two/demo','gave-up',?1)",[ms]).unwrap();
    }
    let rows = collect(&db, 1, &selection()).unwrap().checkouts;
    let ms = &rows[0].duration_ms;
    assert_eq!((ms.n, ms.p50, ms.p95), (20, Some(10), Some(250)));
    assert_eq!(rows[0].decisions.gave_up, 20);
}

#[test]
fn initialized_empty_database_is_read_only_and_absent_schema_is_an_error() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    assert!(open_reader(root).is_err());
    assert_eq!(root.read_dir().unwrap().count(), 0);
    let db = storage::open(root, true).unwrap();
    assert!(collect(&db, 1, &selection()).is_err());
    db.execute_batch(super::super::SCHEMA).unwrap();
    drop(db);
    use std::os::unix::fs::PermissionsExt;
    let path = root.join("ariki.db");
    let snapshot = || {
        (
            std::fs::read(&path).unwrap(),
            path.metadata().unwrap().permissions().mode(),
        )
    };
    let before = snapshot();
    let reader = open_reader(root).unwrap();
    let error = reader
        .execute_batch("CREATE TABLE probe(id INTEGER)")
        .unwrap_err();
    assert_eq!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::ReadOnly)
    );
    let result = collect(&reader, 1, &selection()).unwrap();
    assert_eq!(result.checkouts.len(), 3);
    assert!(result.checkouts.iter().all(|c| c.events == 0));
    drop(reader);
    assert_eq!(snapshot(), before);
    assert_eq!(root.read_dir().unwrap().count(), 1);
}

#[test]
fn observing_a_closed_wal_database_does_not_create_sidecars() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    let db = storage::open(root, true).unwrap();
    db.execute_batch(super::super::SCHEMA).unwrap();
    db.execute_batch("PRAGMA journal_mode=WAL").unwrap();
    drop(db);
    assert_eq!(root.read_dir().unwrap().count(), 1);
    assert!(open_reader(root).is_err());
    assert_eq!(root.read_dir().unwrap().count(), 1);
}
