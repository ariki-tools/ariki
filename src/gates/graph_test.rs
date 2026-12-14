use super::*;
use crate::graph::{available, fixture};

const LIB: &str = "def parse(x):\n    return x\n";
const APP: &str = "from lib import parse\n\ndef main():\n    return parse(1)\n";
const AFTER: [(&str, &str); 1] = [("lib.py", "def parse(x, strict):\n    return x\n")];

#[test]
fn the_notice_is_shown_once_per_session() {
    if !available() {
        return;
    }
    let dir = fixture::changed(&[("lib.py", LIB), ("app.py", APP)], &AFTER);
    let (root, files) = (dir.path(), fixture::names(&AFTER));
    let mut cfg = Config::default();
    let first = graph_notice(root, &cfg, "s1", &files).unwrap();
    assert!(first.contains("app.py:4 in main"), "{first}");
    assert_eq!(graph_notice(root, &cfg, "s1", &files), None);
    assert!(graph_notice(root, &cfg, "s2", &files).is_some());
    assert_eq!(graph_notice(root, &cfg, "s1", &files), None, "per session");
    cfg.checks.graph = false;
    assert_eq!(graph_notice(root, &cfg, "s3", &files), None);
}

#[test]
fn moving_the_same_calls_is_not_a_new_notice() {
    if !available() {
        return;
    }
    let dir = fixture::changed(&[("lib.py", LIB), ("app.py", APP)], &AFTER);
    let (root, cfg) = (dir.path(), Config::default());
    let files = vec!["lib.py".to_string(), "app.py".to_string()];
    assert!(graph_notice(root, &cfg, "s1", &files).is_some());
    std::fs::write(root.join("app.py"), format!("# moved down\n{APP}")).unwrap();
    assert_eq!(graph_notice(root, &cfg, "s1", &files), None);
}

#[test]
fn the_record_starts_over_when_full_or_bad() {
    assert_eq!(kept(json!(["not", "an", "object"])), json!({}));
    assert_eq!(kept(json!({"s1": {}})), json!({"s1": {}}));
    let full: serde_json::Map<String, Value> = (0..SESSIONS)
        .map(|i| (format!("s{i}"), json!({})))
        .collect();
    assert_eq!(kept(Value::Object(full)), json!({}));
}
