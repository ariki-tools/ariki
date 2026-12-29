//! How each agent CLI talks to its hooks: what arrives on stdin, what must be answered.
//!
//! Claude Code and Codex share one dialect; Antigravity (agy) and Cursor have their own.
//! Supporting a new CLI means a parser and the answers here, and an installer in wiring.rs.

use crate::guard::{Decision, Verdict};
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Agent {
    Claude,
    Codex,
    Agy,
    Cursor,
}

impl Agent {
    pub const ALL: [Agent; 4] = [Agent::Claude, Agent::Codex, Agent::Agy, Agent::Cursor];

    pub fn name(self) -> &'static str {
        match self {
            Agent::Claude => "claude",
            Agent::Codex => "codex",
            Agent::Agy => "agy",
            Agent::Cursor => "cursor",
        }
    }

    pub fn binary(self) -> &'static str {
        match self {
            Agent::Cursor => "cursor-agent",
            other => other.name(),
        }
    }

    pub fn parse(name: &str) -> Option<Agent> {
        Agent::ALL.into_iter().find(|a| a.name() == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Kind {
    Baseline,
    SessionStart,
    PreTool,
    PostEdit,
    Stop,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Baseline => "baseline",
            Kind::SessionStart => "session-start",
            Kind::PreTool => "pre-tool",
            Kind::PostEdit => "post-edit",
            Kind::Stop => "stop",
        }
    }
}

#[derive(Debug, Default)]
pub struct Event {
    pub cwd: String,
    pub session: String,
    pub tool: String,
    pub command: String,
    pub files: Vec<String>,
    pub continuation: bool,
    /// The session cannot edit (Claude Code plan mode): gates report, never block.
    pub read_only: bool,
}

const SHELL_TOOLS: &[&str] = &[
    "Bash",
    "Shell",
    "shell",
    "run_command",
    "run_terminal_cmd",
    "exec_command",
];

fn text<'a>(v: &'a Value, keys: &[&str]) -> &'a str {
    keys.iter()
        .find_map(|k| v.get(*k).and_then(Value::as_str).filter(|s| !s.is_empty()))
        .unwrap_or("")
}

/// Files named by a Codex `apply_patch` envelope.
pub fn patch_files(patch: &str) -> Vec<String> {
    const MARKS: [&str; 4] = [
        "*** Add File: ",
        "*** Update File: ",
        "*** Delete File: ",
        "*** Move to: ",
    ];
    patch
        .lines()
        .filter_map(|l| MARKS.iter().find_map(|m| l.strip_prefix(m)))
        .map(|f| f.trim().to_string())
        .collect()
}

fn targets(ev: &mut Event, input: &Value, command_keys: &[&str], path_keys: &[&str]) {
    if SHELL_TOOLS.contains(&ev.tool.as_str()) {
        ev.command = text(input, command_keys).to_string();
    } else if ev.tool == "apply_patch" {
        ev.files = patch_files(text(input, &["command", "input", "patch"]));
    } else {
        ev.files = Some(text(input, path_keys))
            .filter(|p| !p.is_empty())
            .map(str::to_string)
            .into_iter()
            .collect();
    }
}

fn parse_claude_like(data: &Value) -> Event {
    let mut ev = Event {
        cwd: text(data, &["cwd"]).into(),
        session: text(data, &["session_id"]).into(),
        tool: text(data, &["tool_name"]).into(),
        continuation: data["stop_hook_active"].as_bool().unwrap_or(false),
        read_only: data["permission_mode"] == "plan",
        ..Event::default()
    };
    targets(
        &mut ev,
        &data["tool_input"],
        &["command", "cmd"],
        &["file_path", "notebook_path", "path"],
    );
    ev
}

fn first_of(v: &Value) -> &str {
    v.get(0).and_then(Value::as_str).unwrap_or("")
}

fn parse_agy(data: &Value) -> Event {
    let cwd = Some(text(data, &["cwd"]))
        .filter(|c| !c.is_empty())
        .unwrap_or(first_of(&data["workspacePaths"]));
    let call = &data["toolCall"];
    let mut ev = Event {
        cwd: cwd.into(),
        session: text(data, &["conversationId"]).into(),
        tool: text(call, &["name"]).into(),
        continuation: data["continuationActive"].as_bool().unwrap_or(false),
        ..Event::default()
    };
    let paths = [
        "TargetFile",
        "AbsolutePath",
        "file_path",
        "filePath",
        "path",
    ];
    targets(
        &mut ev,
        &call["args"],
        &["CommandLine", "command", "commandLine", "cmd"],
        &paths,
    );
    ev
}

fn parse_cursor(data: &Value) -> Event {
    let cwd = Some(text(data, &["cwd"]))
        .filter(|c| !c.is_empty())
        .unwrap_or(first_of(&data["workspace_roots"]));
    let command = text(data, &["command"]).to_string();
    let file = text(data, &["file_path"]).to_string();
    Event {
        cwd: cwd.into(),
        session: text(data, &["conversation_id", "session_id"]).into(),
        tool: (if !command.is_empty() {
            "shell"
        } else if !file.is_empty() {
            "edit"
        } else {
            ""
        })
        .into(),
        command,
        files: Some(file).filter(|f| !f.is_empty()).into_iter().collect(),
        continuation: data["loop_count"].as_u64().unwrap_or(0) > 0,
        read_only: false,
    }
}

pub fn parse(agent: Agent, data: &Value) -> Event {
    match agent {
        Agent::Claude | Agent::Codex => parse_claude_like(data),
        Agent::Agy => parse_agy(data),
        Agent::Cursor => parse_cursor(data),
    }
}

/// The answer to a shell command, or None to stay out of the CLI's own permission flow.
pub fn answer_pre_tool(agent: Agent, v: &Verdict) -> Option<Value> {
    if v.decision == Decision::Allow {
        return (agent == Agent::Agy).then(|| json!({"decision": "allow"}));
    }
    let reason = crate::util::cap(&format!("Ariki · {} [{}]", v.reason, v.rule), 1);
    let instruction = match v.decision {
        Decision::Ask => "Wait for user confirmation.",
        _ => "Do not retry this command unchanged.",
    };
    Some(match agent {
        Agent::Claude => claude_permission(v.decision.as_str(), &reason),
        // Codex hooks cannot ask: deny, and say who can run it.
        Agent::Codex if v.decision == Decision::Ask => claude_permission(
            "deny",
            &format!(
                "Approval required. {reason} Codex cannot approve this here. Only the user can run it separately if needed."
            ),
        ),
        Agent::Codex => claude_permission("deny", &reason),
        Agent::Agy => json!({"decision": v.decision.as_str(), "reason": reason}),
        Agent::Cursor => {
            json!({"permission": v.decision.as_str(), "user_message": reason, "agent_message": format!("{reason} {instruction}")})
        }
    })
}

fn claude_permission(decision: &str, reason: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": "PreToolUse",
        "permissionDecision": decision, "permissionDecisionReason": reason}})
}

fn context(event: &str, text: &str) -> Value {
    json!({"hookSpecificOutput": {"hookEventName": event, "additionalContext": text}})
}

/// Feed findings back to the model, in each CLI's own way; None when it has no channel.
pub fn answer_feedback(agent: Agent, kind: Kind, text: &str) -> Option<Value> {
    if text.is_empty() {
        return None;
    }
    match (kind, agent) {
        (Kind::PostEdit, Agent::Claude) | (Kind::Stop, Agent::Claude | Agent::Codex) => {
            Some(json!({"decision": "block", "reason": text}))
        }
        (Kind::PostEdit, Agent::Codex) => Some(context("PostToolUse", text)),
        (Kind::Stop, Agent::Agy) => Some(json!({"decision": "continue", "reason": text})),
        (Kind::Stop, Agent::Cursor) => Some(json!({"followup_message": text})),
        (Kind::SessionStart, Agent::Claude | Agent::Codex) => Some(context("SessionStart", text)),
        // agy and Cursor cannot answer an edit; the stop gate repeats the findings.
        _ => None,
    }
}

#[cfg(test)]
#[path = "adapters_test.rs"]
mod tests;

/// A fixed input exercises the parser, default policy and response without executing a shell.
pub fn probe(agent: Agent) -> bool {
    use serde_json::json;
    let command = "git push -f";
    let input = match agent {
        Agent::Claude => json!({"tool_name":"Bash","tool_input":{"command":command}}),
        Agent::Codex => json!({"tool_name":"exec_command","tool_input":{"cmd":command}}),
        Agent::Cursor => json!({"command":command}),
        Agent::Agy => json!({"toolCall":{"name":"run_command","args":{"CommandLine":command}}}),
    };
    let ev = parse(agent, &input);
    let out = crate::hooks::decide(
        agent,
        Kind::PreTool,
        &ev,
        None,
        &crate::config::Config::default(),
    );
    let answer = out.answer.unwrap_or_default();
    let verdict = match agent {
        Agent::Claude | Agent::Codex => &answer["hookSpecificOutput"]["permissionDecision"],
        Agent::Cursor => &answer["permission"],
        Agent::Agy => &answer["decision"],
    };
    verdict == "deny"
}
