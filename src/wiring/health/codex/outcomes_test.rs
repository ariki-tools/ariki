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

#[test]
fn the_byte_limit_includes_trailing_whitespace() {
    let data = json!({"inventory":{"cwd":"/repo","errors":[],"warnings":[],"hooks":[]},
        "events":[{"method":"hook/completed","params":{"run":{"status":"failed"}}}]})
    .to_string();
    let mut input = data.into_bytes();
    input.resize(256 * 1024, b' ');
    let read = |bytes: &[u8]| diagnose(Path::new("/repo"), bytes);
    assert!(read(&input).is_ok());
    input.push(b' ');
    assert!(read(&input).is_err());
}
