use super::*;
use serde_json::json;

#[test]
fn matching_order_alone_never_identifies_a_handler() {
    let row = json!({"key":"/fixture/hooks.json:pre_tool_use:3:2","source":"user","sourcePath":"/fixture/hooks.json","eventName":"preToolUse","handlerType":"command","trustStatus":"managed","displayOrder":2,"enabled":true});
    let lookup = |hooks: &[Value]| slot(&row, hooks, "preToolUse", "user");
    assert_eq!(lookup(std::slice::from_ref(&row)).as_deref(), Some("3/2"));
    assert!(lookup(&[row.clone(), row.clone()]).is_none());
    let mut other = row.clone();
    other["displayOrder"] = json!(9);
    assert!(lookup(&[row.clone(), other]).is_none());
    for (key, value) in [
        ("enabled", json!(false)),
        ("source", json!("project")),
        ("key", json!("PRIVATE")),
        ("sourcePath", json!("/other/hooks.json")),
        ("trustStatus", json!("untrusted")),
        ("trustStatus", json!("modified")),
        ("handlerType", json!("prompt")),
    ] {
        let mut other = row.clone();
        other[key] = value;
        assert!(lookup(&[other]).is_none());
    }
}
