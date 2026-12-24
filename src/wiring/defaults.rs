//! The installer and registration diagnostics share these fresh hook definitions.
use super::{Agent, append_events, array, invalid, object};
use serde_json::{Value, json};
use std::io;

fn cmd(agent: &str, event: &str, timeout: u32) -> Value {
    json!({"type": "command", "command": format!("ariki hook {agent} {event}"), "timeout": timeout})
}

fn stop_cmd(agent: &str) -> Value {
    let mut c = cmd(agent, "stop", 180);
    c["statusMessage"] = json!("ariki: gating your changes");
    c
}

fn claude_style(agent: &str, shell: &str, edit: &str, start: &str) -> Value {
    json!({
        "SessionStart": [{"matcher": start, "hooks": [cmd(agent, "session-start", 10)]}],
        "PreToolUse": [{"matcher": shell, "hooks": [cmd(agent, "pre-tool", 10)]}],
        "PostToolUse": [{"matcher": edit, "hooks": [cmd(agent, "post-edit", 60)]}],
        "Stop": [{"hooks": [stop_cmd(agent)]}],
    })
}

pub(super) fn claude_events() -> Value {
    claude_style(
        "claude",
        "Bash",
        "Edit|Write|MultiEdit|NotebookEdit",
        "startup|resume|clear|compact",
    )
}

pub(super) fn codex_events() -> Value {
    claude_style(
        "codex",
        "^(Bash|exec_command|shell)$",
        "^(apply_patch|Edit|Write)$",
        "startup|resume",
    )
}

pub(super) fn wire_agy(data: &mut Value) {
    let edits = "write_file|edit_file|write_to_file|replace_file_content";
    data["ariki-baseline"] = json!({"SessionStart": [cmd("agy", "baseline", 10)]});
    data["ariki-guard"] =
        json!({"PreToolUse": [{"matcher": "run_command", "hooks": [cmd("agy", "pre-tool", 10)]}]});
    data["ariki-edit"] =
        json!({"PostToolUse": [{"matcher": edits, "hooks": [cmd("agy", "post-edit", 60)]}]});
    data["ariki-stop"] = json!({"Stop": [cmd("agy", "stop", 180)]});
}

pub(super) fn wire_cursor(data: &mut Value) {
    if data["version"].is_null() {
        data["version"] = json!(1);
    }
    for (event, ours) in [
        ("sessionStart", "baseline"),
        ("beforeShellExecution", "pre-tool"),
        ("afterFileEdit", "post-edit"),
        ("stop", "stop"),
    ] {
        let entry = json!([{"command": format!("ariki hook cursor {ours}")}]);
        data["hooks"][event] = entry;
    }
}

pub(super) fn message(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => {
            "claude: hooks in .claude/settings.json (session-start, pre-tool, post-edit, stop)"
        }
        Agent::Codex => {
            "codex: hooks in .codex/hooks.json (review new or changed hooks with /hooks in Codex)"
        }
        Agent::Agy => "agy: hooks in .agents/hooks.json (check with /hooks in agy)",
        Agent::Cursor => {
            "cursor: hooks in .cursor/hooks.json (project level; user level is unreliable in the CLI)"
        }
    }
}

/// Where each agent's project hook file lives, for `doctor`.
pub fn hook_file(agent: Agent) -> &'static str {
    match agent {
        Agent::Claude => ".claude/settings.json",
        Agent::Codex => ".codex/hooks.json",
        Agent::Agy => ".agents/hooks.json",
        Agent::Cursor => ".cursor/hooks.json",
    }
}

fn allow_claude_tools(data: &mut Value) -> io::Result<()> {
    let permissions = object(data, "permissions")?;
    let rules = array(permissions, "allow")?;
    for rule in [json!("Bash(km:*)"), json!("Bash(ariki:*)")] {
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
    Ok(())
}

fn merge_cursor(data: &mut Value) -> io::Result<()> {
    let mut defaults = json!({});
    wire_cursor(&mut defaults);
    if data["version"].is_null() {
        data["version"] = defaults["version"].take();
    }
    append_events(object(data, "hooks")?, &defaults["hooks"])
}

fn merge_agy(data: &mut Value) -> io::Result<()> {
    let mut defaults = json!({});
    wire_agy(&mut defaults);
    for (name, events) in defaults.as_object().ok_or_else(invalid)? {
        append_events(object(data, name)?, events)?;
    }
    Ok(())
}

pub(super) fn merge(agent: Agent, data: &mut Value) -> io::Result<()> {
    match agent {
        Agent::Claude => {
            append_events(object(data, "hooks")?, &claude_events())?;
            allow_claude_tools(data)?;
        }
        Agent::Codex => append_events(object(data, "hooks")?, &codex_events())?,
        Agent::Agy => merge_agy(data)?,
        Agent::Cursor => merge_cursor(data)?,
    }
    Ok(())
}
