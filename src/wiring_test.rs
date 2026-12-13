use super::*;

#[test]
fn merge_keeps_foreign_entries_and_is_idempotent() {
    let foreign =
        json!({"matcher": "Bash", "hooks": [{"type": "command", "command": "other-tool"}]});
    let existing = json!([foreign.clone(), {"hooks": [{"command": "ariki hook claude pre-tool"}]}]);
    let ours = json!([{"hooks": [{"command": "ariki hook claude pre-tool"}]}]);
    let once = merge(&existing, ours.clone());
    assert_eq!(once.as_array().unwrap().len(), 2);
    assert_eq!(once[0], foreign);
    assert_eq!(merge(&once, ours), once);
}
