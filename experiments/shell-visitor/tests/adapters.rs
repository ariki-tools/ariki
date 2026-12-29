//! Synthetic inputs only. Neither reply is sent to a client.
use ariki::{
    adapters::{Agent, Kind, answer_pre_tool, parse},
    config::Config,
    guard::{Decision, Verdict},
    hooks::decide,
};
use serde_json::{Value, json};
use shell_visitor_experiment::shadow;

fn event(agent: Agent, line: &str) -> Value {
    match agent {
        Agent::Claude => json!({"tool_name":"Bash","tool_input":{"command":line}}),
        Agent::Codex => json!({"tool_name":"exec_command","tool_input":{"cmd":line}}),
        Agent::Cursor => json!({"command":line}),
        Agent::Agy => json!({"toolCall":{"name":"run_command","args":{"CommandLine":line}}}),
    }
}

fn claude_reply(action: &str, reason: &str) -> Value {
    json!({"hookSpecificOutput":{
        "hookEventName":"PreToolUse",
        "permissionDecision":action,
        "permissionDecisionReason":reason
    }})
}

fn expected(agent: Agent, action: Decision) -> Option<Value> {
    let reason = match action {
        Decision::Allow => return (agent == Agent::Agy).then(|| json!({"decision":"allow"})),
        Decision::Ask => "ariki [guard.sudo]: Runs with root privileges.",
        Decision::Deny => "ariki [guard.extra-deny]: Blocked by .ariki.toml rule: ^inspect$",
    };
    let permission = if action == Decision::Ask {
        "ask"
    } else {
        "deny"
    };
    Some(match agent {
        Agent::Claude => claude_reply(permission, reason),
        Agent::Codex if action == Decision::Ask => claude_reply(
            "deny",
            &format!("{reason} Ask the user to run it if it is really needed."),
        ),
        Agent::Codex => claude_reply("deny", reason),
        Agent::Cursor => {
            json!({"permission":permission,"user_message":reason,"agent_message":reason})
        }
        Agent::Agy => json!({"decision":permission,"reason":reason}),
    })
}

fn reply(agent: Agent, verdict: &Verdict, wanted: Decision) {
    assert_eq!(verdict.decision, wanted);
    assert_eq!(
        answer_pre_tool(agent, verdict),
        expected(agent, wanted),
        "{agent:?}"
    );
}

fn compare(line: &str, decisions: (Decision, Decision), unresolved: bool) {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^inspect$".into()];
    for agent in Agent::ALL {
        let decoded = parse(agent, &event(agent, line));
        assert_eq!(decoded.command, line);
        let original = decide(agent, Kind::PreTool, &decoded, None, &cfg);
        let candidate = shadow(&decoded.command, &cfg);
        assert_eq!(candidate.unresolved, unresolved);
        assert!(candidate.verdict.decision >= decisions.0);
        assert_eq!(original.decision, decisions.0.as_str());
        assert_eq!(original.answer, expected(agent, decisions.0));
        reply(agent, &candidate.verdict, decisions.1);
    }
}

#[test]
fn corpus_with_the_denial_only_policy() {
    use Decision::*;
    let rows: Value =
        serde_json::from_str(include_str!("../../../docs/rfcs/0011-shell-cases.json")).unwrap();
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 22);
    for (index, row) in rows.iter().enumerate() {
        let id = index + 1;
        assert_eq!(row["id"], id);
        let decisions = match id {
            18 => (Deny, Deny),
            9 | 11 | 21 => (Allow, Deny),
            _ => (Allow, Allow),
        };
        compare(
            row["input"].as_str().unwrap(),
            decisions,
            (14..=16).contains(&id),
        );
    }
}

#[test]
fn unresolved_commands_preserve_prompts_and_stronger_findings() {
    use Decision::*;
    compare("sudo example", (Ask, Ask), true);
    compare("sudo example; inspect", (Ask, Deny), true);
    compare("sudo example; a | b | c", (Ask, Ask), true);
    compare("echo '$(inspect)'", (Allow, Allow), false);
    compare("cat <<'END'\n$(inspect)\nEND\n", (Allow, Allow), false);
    compare("echo 'build && inspect'", (Allow, Allow), false);
}

#[test]
fn equal_severity_keeps_the_original_reason() {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^scan && inspect$".into(), "^inspect$".into()];
    let line = "scan && inspect";
    let original = ariki::guard::check_command(line, &cfg);
    let observed = shadow(line, &cfg);
    assert_eq!(observed.verdict.decision, Decision::Deny);
    assert_eq!(observed.verdict.rule, original.rule);
    assert_eq!(observed.verdict.reason, original.reason);
}
