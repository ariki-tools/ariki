use super::*;
use serde_json::json;

#[test]
fn completion_requires_a_terminal_synchronous_status() {
    let message = json!({"method":"hook/completed"});
    for status in ["completed", "failed", "blocked", "stopped"] {
        let run = json!({"executionMode":"sync","status":status});
        assert_eq!(is_completion(&message, &run), Ok(true));
    }
    for run in [
        json!({"executionMode":"async","status":"completed"}),
        json!({"executionMode":"sync","status":"running"}),
    ] {
        assert!(is_completion(&message, &run).is_err());
    }
}
