use super::*;
use serde_json::json;

const FILE: &str = "/repo/.codex/hooks.json";

fn hook() -> Value {
    json!({"key":format!("{FILE}:pre_tool_use:0:1"),"source":"project",
        "sourcePath":FILE,"eventName":"preToolUse","handlerType":"command",
        "enabled":true,"trustStatus":"trusted","statusMessage":"PRIVATE"})
}

fn result(hooks: Value) -> Value {
    json!({"cwd":"/repo","warnings":[],"errors":[],"hooks":hooks})
}

fn mixed() -> Value {
    json!({"hooks":{"PreToolUse":[{"hooks":[
        {"type":"command","command":"other PRIVATE","statusMessage":"Command safety"},
        {"type":"command","command":"ariki hook codex pre-tool","statusMessage":"PRIVATE"}
    ]}]}})
}

fn inspect(data: &Value) -> String {
    let lines = report(
        Path::new("/repo"),
        Scope::Project,
        Path::new(FILE),
        &mixed(),
        data,
    );
    assert_eq!(lines.len(), 1);
    lines.into_iter().next().unwrap()
}

#[test]
fn mixed_group_uses_the_exact_slot_and_fixed_labels() {
    let mut sibling = hook();
    sibling["key"] = json!(format!("{FILE}:pre_tool_use:0:0"));
    sibling["trustStatus"] = json!("untrusted");
    assert_eq!(
        inspect(&result(json!([sibling, hook()]))),
        "Configured timeout unknown · Command safety (project 0/1): listed, enabled, command unverified, slot trust: trusted"
    );
    assert!(inspect(&result(json!([sibling]))).ends_with("discovery and trust unknown"));
    assert!(inspect(&result(json!([]))).ends_with("not listed, trust unknown"));
}

#[test]
fn trust_and_enablement_are_independent() {
    for (status, expected) in [
        ("managed", "managed"),
        ("untrusted", "untrusted"),
        ("modified", "modified"),
        ("PRIVATE", "unknown"),
    ] {
        let mut entry = hook();
        entry["trustStatus"] = json!(status);
        entry["enabled"] = json!(false);
        assert!(inspect(&result(json!([entry]))).ends_with(&format!(
            "disabled, command unverified, slot trust: {expected}"
        )));
    }
}

#[test]
fn incomplete_or_ambiguous_evidence_cannot_confirm_discovery() {
    let mut data = result(json!([hook()]));
    let unknown = |value: &Value| assert!(inspect(value).ends_with("discovery and trust unknown"));
    unknown(&Value::Null);
    unknown(&result(json!([hook(), hook()])));
    for (key, value) in [
        ("source", "user"),
        ("sourcePath", "/elsewhere"),
        ("eventName", "stop"),
        ("key", "future"),
        ("handlerType", "other"),
        ("enabled", "yes"),
    ] {
        let mut entry = hook();
        entry[key] = json!(value);
        unknown(&result(json!([entry])));
    }
    for key in ["errors", "warnings", "cwd", "hooks"] {
        let mut bad = data.clone();
        bad[key] = json!("PRIVATE");
        unknown(&bad);
    }
    data["warnings"] = json!(["PRIVATE"]);
    unknown(&data);
}

#[test]
fn user_inventory_never_confirms_project_discovery() {
    let file = "/user/.codex/hooks.json";
    let mut entry = hook();
    entry["source"] = json!("user");
    entry["sourcePath"] = json!(file);
    entry["key"] = json!(format!("{file}:pre_tool_use:0:1"));
    let data = result(json!([entry]));
    assert!(inspect(&data).ends_with("not listed, trust unknown"));
    let lines = report(
        Path::new("/repo"),
        Scope::User,
        Path::new(file),
        &mixed(),
        &data,
    );
    assert_eq!(
        lines,
        [
            "Configured timeout unknown · Command safety (user 0/1): listed, enabled, command unverified, slot trust: trusted"
        ]
    );
}

#[test]
fn foreign_handlers_cannot_claim_an_ariki_label() {
    let mut manifest = mixed();
    manifest["hooks"]["PreToolUse"][0]["hooks"][1]["command"] =
        json!("echo ariki hook codex pre-tool");
    assert!(
        report(
            Path::new("/repo"),
            Scope::Project,
            Path::new(FILE),
            &manifest,
            &result(json!([hook()]))
        )
        .is_empty()
    );
}

#[test]
fn each_generated_event_has_a_distinct_inventory_slot() {
    let manifest = json!({"hooks":crate::wiring::codex_events()});
    let mut hooks = Vec::new();
    for (event, token) in [
        ("sessionStart", "session_start"),
        ("preToolUse", "pre_tool_use"),
        ("postToolUse", "post_tool_use"),
        ("stop", "stop"),
    ] {
        let mut entry = hook();
        entry["eventName"] = json!(event);
        entry["key"] = json!(format!("{FILE}:{token}:0:0"));
        hooks.push(entry);
    }
    let lines = report(
        Path::new("/repo"),
        Scope::Project,
        Path::new(FILE),
        &manifest,
        &result(json!(hooks)),
    );
    assert_eq!(lines.len(), 4);
    assert!(
        lines
            .iter()
            .all(|line| line.ends_with("listed, enabled, command unverified, slot trust: trusted"))
    );
}

#[test]
fn absolute_direct_command_keeps_its_slot() {
    let mut manifest = mixed();
    let groups = &mut manifest["hooks"]["PreToolUse"];
    groups[0]["hooks"][1]["command"] = json!("/tools/ariki hook codex pre-tool");
    let target = json!("ariki hook codex pre-tool");
    assert_eq!(slots(groups, &target).collect::<Vec<_>>(), [(0, 1)]);
}

#[test]
fn command_must_match_the_literal_manifest_even_when_both_resolve_to_ariki() {
    let mut entry = hook();
    entry["command"] = json!("ariki hook codex pre-tool");
    assert_eq!(
        inspect(&result(json!([entry]))),
        "Configured timeout unknown · Command safety (project 0/1): listed, enabled, trust: trusted"
    );
    for different in [
        json!("/PRIVATE/ariki hook codex pre-tool"),
        json!("ariki hook codex pre-tool "),
        json!("other PRIVATE"),
        json!(null),
        json!(true),
    ] {
        entry["command"] = different;
        assert_eq!(
            inspect(&result(json!([entry]))),
            "Configured timeout unknown · Command safety (project 0/1): discovery and trust unknown"
        );
    }
}

#[test]
fn timeout_is_local_to_the_handler_even_when_inventory_disagrees() {
    let mut manifest = mixed();
    let handlers = &mut manifest["hooks"]["PreToolUse"][0]["hooks"];
    handlers[0]["timeout"] = json!(999);
    handlers[1]["timeout"] = json!(17);
    let mut row = hook();
    row["timeoutSec"] = json!(1234);
    row["timeout"] = json!(1234);
    row["enabled"] = json!(false);
    let inventory = result(json!([row]));
    let lines = report(
        Path::new("/repo"),
        Scope::Project,
        Path::new(FILE),
        &manifest,
        &inventory,
    );
    assert_eq!(
        lines,
        [
            "Configured timeout 17s · Command safety (project 0/1): listed, disabled, command unverified, slot trust: trusted"
        ]
    );
}

#[test]
fn invalid_timeouts_never_echo_the_manifest() {
    for value in [
        json!(null),
        json!(false),
        json!(0),
        json!(-1),
        json!(0.2),
        json!("PRIVATE"),
    ] {
        assert_eq!(display::timeout(&json!({"timeout":value})), "unknown");
    }
}
