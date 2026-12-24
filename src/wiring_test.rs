use super::*;
use std::{fs, os::unix::fs::symlink};

fn twice(agent: Agent, original: &Value) -> Value {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(hook_file(agent));
    write_json(&path, original).unwrap();
    install(agent, root.path()).unwrap();
    let once: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    // A second run must leave even the user's choice of whitespace intact.
    let compact = once.to_string();
    fs::write(&path, &compact).unwrap();
    install(agent, root.path()).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), compact);
    once
}

#[test]
fn mixed_handlers_keep_their_matcher_positions_and_reviewed_settings() {
    for (agent, name) in [(Agent::Claude, "claude"), (Agent::Codex, "codex")] {
        let groups = json!([
            {"hooks":[{"command":"before"}]},
            {"matcher":"custom","hooks":[
                {"command":"first"},
                {"type":"command","command":format!("ariki hook {name} pre-tool"),
                 "timeout":33,"statusMessage":"custom label"},
                {"command":"last"}
            ]},
            {"hooks":[{"command":"after"}]}
        ]);
        let original = json!({"hooks":{"PreToolUse":groups},"extra":true});
        let result = twice(agent, &original);
        assert_eq!(result["hooks"]["PreToolUse"], groups);
        assert_eq!(result["extra"], true);
        assert_eq!(result["hooks"]["Stop"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn mentions_and_other_commands_do_not_replace_the_missing_handler() {
    let group = json!({"hooks":[
        {"command":"echo ariki hook codex stop"},
        {"command":"ariki hook claude stop"},
        {"command":"ariki hook codex stop-extra"},
        {"type":"prompt","prompt":"ariki hook codex stop"}
    ]});
    let result = twice(Agent::Codex, &json!({"hooks":{"Stop":[group]}}));
    assert_eq!(
        result["hooks"]["Stop"],
        json!([group, codex_events()["Stop"][0]])
    );
}

#[test]
fn existing_duplicates_and_absolute_commands_are_left_for_review() {
    let groups = json!([{"hooks":[
        {"type":"command","command":"/tools/ariki hook codex stop"},
        {"command":"third-party"}
    ]}]);
    let original = json!({"hooks":{"Stop":groups}});
    assert_eq!(twice(Agent::Codex, &original)["hooks"]["Stop"], groups);
    let duplicate = json!([groups[0], groups[0]]);
    let original = json!({"hooks":{"Stop":duplicate}});
    assert_eq!(twice(Agent::Codex, &original)["hooks"]["Stop"], duplicate);
}

#[test]
fn named_and_flat_hooks_keep_third_party_entries() {
    let mixed = json!({"matcher":"custom","hooks":[
        {"command":"third-party"},{"command":"ariki hook agy pre-tool"}
    ]});
    let original = json!({"ariki-guard":{"PreToolUse":[mixed],"other":42},"ariki-custom":{}});
    let result = twice(Agent::Agy, &original);
    assert_eq!(result["ariki-guard"], original["ariki-guard"]);
    assert_eq!(result["ariki-custom"], json!({}));
    let flat = json!([{"command":"ariki hook cursor stop","timeout":42},{"command":"after"}]);
    let result = twice(Agent::Cursor, &json!({"version":2,"hooks":{"stop":flat}}));
    assert_eq!(result["hooks"]["stop"], flat);
    assert_eq!(result["version"], 2);
}

#[test]
fn malformed_or_linked_hook_settings_are_never_replaced() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join(hook_file(Agent::Codex));
    fs::create_dir(path.parent().unwrap()).unwrap();
    for text in ["{", "[]", r#"{"hooks":{"Stop":{}}}"#] {
        fs::write(&path, text).unwrap();
        assert!(install(Agent::Codex, root.path()).is_err());
        assert_eq!(fs::read_to_string(&path).unwrap(), text);
    }
    let target = root.path().join("original");
    fs::rename(&path, &target).unwrap();
    fs::write(&target, "{}").unwrap();
    symlink(&target, &path).unwrap();
    assert!(install(Agent::Codex, root.path()).is_err());
    assert_eq!(fs::read_to_string(target).unwrap(), "{}");
}

#[test]
fn linked_directory_does_not_receive_a_new_hook_file() {
    let root = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    symlink(target.path(), root.path().join(".codex")).unwrap();
    assert!(install(Agent::Codex, root.path()).is_err());
    assert!(!target.path().join("hooks.json").exists());
}

#[test]
fn unrelated_group_metadata_cannot_hide_a_missing_command() {
    let mixed = json!({"matcher":"Bash","hooks":[
        {"command":"other","statusMessage":"ariki hook claude pre-tool"},
        {"type":"prompt","command":"ariki hook claude pre-tool"}
    ]});
    let original = json!({"hooks":{"PreToolUse":[mixed]},"permissions":{"allow":["custom"]}});
    let installed = twice(Agent::Claude, &original);
    let groups = &installed["hooks"]["PreToolUse"];
    assert_eq!(groups, &json!([mixed, claude_events()["PreToolUse"][0]]));
    assert_eq!(installed["permissions"]["allow"][0], "custom");
}

#[test]
fn invalid_last_manifest_stops_before_scaffolding() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    assert!(crate::util::git_output(&["init", "-q"], dir, 5).ok());
    let path = dir.join(hook_file(Agent::Codex));
    fs::create_dir(path.parent().unwrap()).unwrap();
    fs::write(&path, "{").unwrap();
    let err =
        crate::install::configure(dir, &[Agent::Claude, Agent::Codex], false, false).unwrap_err();
    assert!(err.to_string().contains(".codex/hooks.json"), "{err}");
    assert!(!dir.join(".ariki.toml").exists());
    assert!(!dir.join(hook_file(Agent::Claude)).exists());
}

#[test]
fn ambiguous_launchers_require_review_without_writes() {
    for cmd in [
        "$HOME/.cargo/bin/ariki hook codex stop",
        "env A=1 /opt/ariki hook codex stop",
        "$(command -v ariki) hook codex stop",
        "RUST_LOG=debug ariki hook codex stop",
        "ariki hook codex stop || fallback",
        "command -v ariki >/dev/null && ariki hook codex stop",
        "ariki  hook codex stop",
        r#""$ARIKI_BIN" hook codex stop"#,
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(hook_file(Agent::Codex));
        let data = json!({"hooks":{"Stop":[{"hooks":[{"command":cmd}]}]}});
        write_json(&path, &data).unwrap();
        let err = install(Agent::Codex, tmp.path()).unwrap_err();
        assert!(err.to_string().contains("use a direct ariki command"));
        assert_eq!(load_json(&path), data);
    }
}

#[test]
fn quoted_literal_and_padding_keep_a_single_command() {
    let cmd = "  '/opt/my tools/ariki' hook codex stop ";
    let groups = json!([{"hooks":[{"type":"command","command":cmd}]}]);
    let data = json!({"hooks":{"Stop":groups}});
    assert_eq!(twice(Agent::Codex, &data)["hooks"]["Stop"], groups);
    assert_eq!(health::direct(cmd), "ariki hook codex stop");
}

#[test]
fn malformed_direct_handlers_require_review_before_install() {
    for agent in [Agent::Claude, Agent::Codex] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(hook_file(agent));
        let name = if agent == Agent::Codex {
            "codex"
        } else {
            "claude"
        };
        let cmd = format!("ariki hook {name} stop");
        for entry in [
            json!({"hooks":{"type":"command","command":cmd}}),
            json!({"command":cmd}),
            json!({"hooks":[{"command":cmd}]}),
        ] {
            let original = json!({"hooks":{"Stop":[entry]}});
            write_json(&path, &original).unwrap();
            let err = install(agent, dir.path()).unwrap_err();
            assert!(err.to_string().contains("Stop: invalid"));
            assert_eq!(load_json(&path), original);
        }
    }
}

#[test]
fn named_blocks_share_one_event_inventory() {
    use presence::{Presence, inspect};
    let mixed = json!({"matcher":"custom","hooks":[{"command":"other"},{"type":"command","command":"ariki hook agy pre-tool"}]});
    let custom = json!({"ariki-custom":{"PreToolUse":[mixed]}});
    let mut data = twice(Agent::Agy, &custom);
    assert_eq!(data["ariki-custom"], custom["ariki-custom"]);
    assert!(data.get("ariki-guard").is_none());
    let mut defaults = json!({});
    wire_agy(&mut defaults);
    let pointer = "/ariki-guard/PreToolUse";
    let group = &defaults.pointer(pointer).unwrap()[0];
    assert!(matches!(inspect(&data, pointer, group), Presence::Custom));
    data["ariki-guard"] = defaults["ariki-guard"].clone();
    assert!(matches!(
        inspect(&data, pointer, group),
        Presence::Duplicate
    ));
    let other = json!({"other":{"Stop":[mixed],"PreToolUse":[{"hooks":[{"type":"prompt","command":"ariki hook agy pre-tool"}]}]}});
    let added = twice(Agent::Agy, &other);
    assert_eq!(added["ariki-guard"], defaults["ariki-guard"]);
}

#[test]
fn installer_names_events_with_non_default_filters() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(hook_file(Agent::Claude));
    let mut groups = claude_events();
    groups["PreToolUse"][0]["matcher"] = json!("Edit");
    groups["Stop"][0]["hooks"][0]["timeout"] = json!(55);
    write_json(&file, &json!({"hooks":groups})).unwrap();
    let message = install(Agent::Claude, dir.path()).unwrap();
    assert!(message.contains("PreToolUse") && message.contains("Stop"));
    assert_eq!(load_json(&file)["hooks"], groups);
}
