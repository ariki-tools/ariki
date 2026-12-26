use super::*;
use serde_json::json;

#[test]
fn only_canonical_positions_are_printable() {
    let read = |suffix: &str| {
        let path = "/example/hooks.json";
        let row = json!({"sourcePath":path, "key":format!("{path}:session_start:{suffix}")});
        coordinates(&row, "sessionStart")
    };
    assert_eq!(read("0:1").as_deref(), Some("0/1"));
    for invalid in ["-1:0", "00:1", "1:2:3", "PRIVATE", "0:4294967296"] {
        assert!(read(invalid).is_none());
    }
}
