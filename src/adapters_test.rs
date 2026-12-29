use super::*;

#[test]
fn claude_bash_and_edit() {
    let ev = parse(
        Agent::Claude,
        &json!({"session_id": "s", "cwd": "/r", "tool_name": "Bash", "tool_input": {"command": "ls"}}),
    );
    assert_eq!(
        (ev.command.as_str(), ev.session.as_str(), ev.cwd.as_str()),
        ("ls", "s", "/r")
    );
    let ev = parse(
        Agent::Claude,
        &json!({"tool_name": "Edit", "tool_input": {"file_path": "/r/a.py"}}),
    );
    assert_eq!(ev.files, vec!["/r/a.py"]);
}

#[test]
fn codex_apply_patch() {
    let patch = "*** Begin Patch\n*** Update File: src/a.rs\n@@\n-x\n+y\n*** Add File: src/b.rs\n+z\n\
                 *** Update File: old.rs\n*** Move to: new.rs\n*** End Patch";
    let ev = parse(
        Agent::Codex,
        &json!({"tool_name": "apply_patch", "tool_input": {"command": patch}}),
    );
    assert_eq!(ev.files, vec!["src/a.rs", "src/b.rs", "old.rs", "new.rs"]);
}

#[test]
fn agy_and_cursor() {
    let data = json!({"conversationId": "c", "workspacePaths": ["/w"],
                      "toolCall": {"name": "run_command", "args": {"CommandLine": "git push -f"}}});
    let ev = parse(Agent::Agy, &data);
    assert_eq!(
        (ev.command.as_str(), ev.cwd.as_str(), ev.session.as_str()),
        ("git push -f", "/w", "c")
    );
    assert!(parse(Agent::Agy, &json!({"continuationActive": true})).continuation);
    let ev = parse(
        Agent::Cursor,
        &json!({"command": "ls", "cwd": "/c", "conversation_id": "k"}),
    );
    assert_eq!((ev.command.as_str(), ev.cwd.as_str()), ("ls", "/c"));
    assert!(
        parse(
            Agent::Cursor,
            &json!({"status": "completed", "loop_count": 1})
        )
        .continuation
    );
}

#[test]
fn answers_per_agent() {
    let deny = Verdict {
        decision: Decision::Deny,
        rule: "guard.no-verify".into(),
        reason: "no".into(),
    };
    assert_eq!(
        answer_pre_tool(Agent::Claude, &deny).unwrap()["hookSpecificOutput"]["permissionDecision"],
        "deny"
    );
    assert_eq!(
        answer_pre_tool(Agent::Agy, &deny).unwrap()["decision"],
        "deny"
    );
    assert_eq!(
        answer_pre_tool(Agent::Cursor, &deny).unwrap()["permission"],
        "deny"
    );
    let ask = Verdict {
        decision: Decision::Ask,
        ..deny
    };
    assert_eq!(
        answer_pre_tool(Agent::Codex, &ask).unwrap()["hookSpecificOutput"]["permissionDecision"],
        "deny"
    );
    assert!(answer_pre_tool(Agent::Claude, &Verdict::allow()).is_none());
    assert_eq!(
        answer_pre_tool(Agent::Agy, &Verdict::allow()).unwrap()["decision"],
        "allow"
    );
}

#[test]
fn stop_feedback() {
    assert_eq!(
        answer_feedback(Agent::Claude, Kind::Stop, "x").unwrap(),
        json!({"decision": "block", "reason": "x"})
    );
    assert_eq!(
        answer_feedback(Agent::Agy, Kind::Stop, "x").unwrap()["decision"],
        "continue"
    );
    assert_eq!(
        answer_feedback(Agent::Cursor, Kind::Stop, "x").unwrap(),
        json!({"followup_message": "x"})
    );
    assert!(answer_feedback(Agent::Claude, Kind::Stop, "").is_none());
}

#[test]
fn project_denials_keep_private_patterns_out_of_all_clients() {
    let mut cfg = crate::config::Config::default();
    cfg.guard.extra_deny = vec!["private_marker".into()];
    let deny = crate::guard::check_command("touch private_marker", &cfg);
    for agent in [Agent::Claude, Agent::Codex, Agent::Agy, Agent::Cursor] {
        let out = answer_pre_tool(agent, &deny).unwrap();
        let text = out.to_string();
        assert!(text.contains("guard.extra-deny") && text.contains("project owner"));
        assert!(!text.contains("private_marker"));
    }
    assert!(deny.reason.contains("#1"));
    let cursor = answer_pre_tool(Agent::Cursor, &deny).unwrap();
    assert_ne!(cursor["user_message"], cursor["agent_message"]);
    assert!(
        cursor["agent_message"]
            .as_str()
            .unwrap()
            .contains("Do not retry")
    );
}

#[test]
fn codex_denies_pending_approval_without_suggesting_a_bypass() {
    let ask = crate::guard::explain("guard.discard-work").unwrap();
    let out = answer_pre_tool(Agent::Codex, &ask).unwrap();
    let hook = &out["hookSpecificOutput"];
    assert_eq!(hook["permissionDecision"], "deny");
    assert!(
        hook["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .contains("Only the user")
    );
    assert!(
        hook["permissionDecisionReason"]
            .as_str()
            .unwrap()
            .contains("Approval required")
    );
    assert_eq!(
        answer_pre_tool(Agent::Cursor, &ask).unwrap()["permission"],
        "ask"
    );
}
