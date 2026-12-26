use super::*;
use serde_json::json;

#[test]
fn only_a_single_exact_client_error_reports_an_exit() {
    let error = json!({"kind":"error","text":"hook exited with code 255"});
    let mut run = json!({"status":"failed","entries":[error]});
    assert_eq!(exit_code(&run), Some(255));
    run["status"] = json!("blocked");
    assert_eq!(exit_code(&run), None);
    run["status"] = json!("failed");
    run["entries"] = json!([error, error]);
    assert_eq!(exit_code(&run), None);
    for code in ["0", "+5", "01", "256", "5 PRIVATE"] {
        run["entries"] = json!([{"kind":"error","text":format!("hook exited with code {code}")}]);
        assert_eq!(exit_code(&run), None);
    }
}
