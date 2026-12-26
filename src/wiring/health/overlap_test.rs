use super::*;
use serde_json::json;

#[test]
fn matches_only_identical_commands_in_the_same_matcher() {
    let group = json!({"matcher":"PRIVATE", "hooks":[
        {"type":"prompt","command":"hidden"},
        {"type":"command","command":"hidden"}
    ]});
    let local = json!([group]);
    let mut user = json!([group, group]);
    user[0]["matcher"] = json!("other");
    assert_eq!(repeats(&local, &user), ["project 0/1 and user 1/1"]);
    user[1]["hooks"][1]["command"] = json!("different");
    assert!(repeats(&local, &user).is_empty());
    assert_eq!(
        repeats(&json!([group, group]), &Value::Null),
        ["project 0/1 and project 1/1"]
    );
}

#[test]
fn absent_empty_and_invalid_matchers_stay_distinct() {
    let group = json!({"hooks":[{"type":"command","command":"example"}]});
    let mut other = group.clone();
    for matcher in [json!(""), json!(true), Value::Null] {
        other["matcher"] = matcher;
        assert!(repeats(&json!([group]), &json!([other])).is_empty());
    }
}
