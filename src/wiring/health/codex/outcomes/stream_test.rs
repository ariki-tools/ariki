use super::*;
use serde_json::json;

fn read(lines: &[Value]) -> (Result<(), String>, String) {
    let mut feed = json!({"cwd":"/repo","warnings":[],"errors":[],"hooks":[]}).to_string();
    for line in lines {
        feed.push('\n');
        feed.push_str(&line.to_string());
    }
    let mut output = vec![];
    let result = follow(Path::new("/repo"), feed.as_bytes(), &mut output);
    (result, String::from_utf8(output).unwrap())
}

fn notification(id: &str, status: &str) -> Value {
    let method = if status == "running" {
        "hook/started"
    } else {
        "hook/completed"
    };
    json!({"method":method,"params":{"threadId":"PRIVATE","run":{
        "eventName":"sessionStart","source":"user","scope":"thread","startedAt":12,
        "sourcePath":"/PRIVATE/hooks.json","displayOrder":1,"id":id,"executionMode":"sync",
        "handlerType":"command","status":status,"durationMs":5,"statusMessage":"PRIVATE",
        "entries":[{"kind":"error","text":"hook exited with code 255"}]
    }}})
}

#[test]
fn interleaved_notifications_report_only_matched_results() {
    let (result, report) = read(&[
        notification("a", "running"),
        notification("b", "running"),
        notification("b", "blocked"),
        notification("a", "failed"),
    ]);
    result.unwrap();
    assert!(report.contains("2 paired"));
    assert!(report.contains("failed · duration_ms 5 · reported_exit 255"));
    assert!(report.contains("blocked · duration_ms 5 · reported_exit unknown"));
    assert!(!report.contains("PRIVATE"));
}

#[test]
fn rejects_missing_duplicate_mismatched_and_unrelated_events() {
    let start = notification("a", "running");
    let end = notification("a", "completed");
    for events in [
        vec![],
        vec![start.clone()],
        vec![end.clone()],
        vec![start.clone(), start.clone()],
        vec![start.clone(), end.clone(), end.clone()],
        vec![json!({"method":"PRIVATE"})],
    ] {
        let (result, report) = read(&events);
        assert!(!result.unwrap_err().contains("PRIVATE"));
        assert!(!report.contains("Capture ended"));
    }
    for key in [
        "threadId",
        "turnId",
        "run/sourcePath",
        "run/displayOrder",
        "run/scope",
        "run/executionMode",
        "run/id",
    ] {
        let mut changed = end.clone();
        let field = format!("/params/{key}");
        changed["params"]["turnId"] = Value::Null;
        *changed.pointer_mut(&field).unwrap() = json!("different");
        let (result, report) = read(&[start.clone(), changed]);
        assert!(result.is_err() && report.is_empty());
    }
}

#[test]
fn repeated_stop_may_cross_a_clock_boundary() {
    let mut begin = notification("stop:0:/fixture/hooks.json", "running");
    begin["params"]["run"]["eventName"] = json!("stop");
    let mut end = begin.clone();
    end["method"] = json!("hook/completed");
    end["params"]["run"]["startedAt"] = json!(13);
    end["params"]["run"]["status"] = json!("blocked");
    let (result, text) = read(&[begin.clone(), end.clone(), begin, end]);
    result.unwrap();
    assert_eq!(text.matches("Paired · stop").count(), 2);
}

#[test]
fn incomplete_positions_cannot_establish_a_pair() {
    for field in ["sourcePath", "handlerType", "displayOrder"] {
        let mut events = [notification("a", "running"), notification("a", "completed")];
        for event in &mut events {
            event["params"]["run"]
                .as_object_mut()
                .unwrap()
                .remove(field);
        }
        let (result, report) = read(&events);
        assert!(result.is_err() && report.is_empty());
    }
}
