//! Agent CLI hook files: merge ariki's entries, keep everything else.
//!
//! Each installer replaces only entries that already call `ariki hook`, so running it
//! twice changes nothing and nothing the user or other tools wrote is lost.

pub mod health;
use crate::adapters::Agent;
use serde_json::{Value, json};
use std::path::Path;

pub fn load_json(path: &Path) -> Value {
    let Ok(text) = std::fs::read_to_string(path) else {
        return json!({});
    };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let backup = path.with_extension(format!("json.bak-{}", crate::util::now() as u64));
        let _ = std::fs::copy(path, backup);
        json!({})
    })
}

pub fn write_json(path: &Path, data: &Value) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(data).unwrap_or_default();
    std::fs::write(path, text + "\n")
}

fn is_ours(entry: &Value) -> bool {
    entry.to_string().contains("ariki hook")
}

/// Keep the user's entries, drop old ariki ones, append the current ariki ones.
fn merge(existing: &Value, ours: Value) -> Value {
    let mut kept: Vec<Value> = existing
        .as_array()
        .into_iter()
        .flatten()
        .filter(|e| !is_ours(e))
        .cloned()
        .collect();
    kept.extend(ours.as_array().into_iter().flatten().cloned());
    Value::Array(kept)
}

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

fn merge_events(data: &mut Value, ours: Value) {
    let hooks = &mut data["hooks"];
    for (event, groups) in ours.as_object().into_iter().flatten() {
        hooks[event] = merge(&hooks[event], groups.clone());
    }
}

fn allow_claude_tools(allow: &mut Value) {
    if !allow.is_array() {
        *allow = json!([]);
    }
    let rules = allow.as_array_mut().expect("initialized permissions array");
    for rule in [json!("Bash(km:*)"), json!("Bash(ariki:*)")] {
        if !rules.contains(&rule) {
            rules.push(rule);
        }
    }
}

fn claude_events() -> Value {
    claude_style(
        "claude",
        "Bash",
        "Edit|Write|MultiEdit|NotebookEdit",
        "startup|resume|clear|compact",
    )
}

fn install_claude(root: &Path) -> std::io::Result<String> {
    let path = root.join(".claude/settings.json");
    let mut data = load_json(&path);
    merge_events(&mut data, claude_events());
    allow_claude_tools(&mut data["permissions"]["allow"]);
    write_json(&path, &data)?;
    Ok("claude: hooks in .claude/settings.json (session-start, pre-tool, post-edit, stop)".into())
}

fn codex_events() -> Value {
    claude_style(
        "codex",
        "^(Bash|exec_command|shell)$",
        "^(apply_patch|Edit|Write)$",
        "startup|resume",
    )
}

fn install_codex(root: &Path) -> std::io::Result<String> {
    let path = root.join(".codex/hooks.json");
    let mut data = load_json(&path);
    merge_events(&mut data, codex_events());
    write_json(&path, &data)?;
    Ok("codex: hooks in .codex/hooks.json (trust them once with /hooks in codex)".into())
}

fn wire_agy(data: &mut Value) {
    if let Some(map) = data.as_object_mut() {
        map.retain(|name, _| !name.starts_with("ariki-"));
    }
    let edits = "write_file|edit_file|write_to_file|replace_file_content";
    data["ariki-baseline"] = json!({"SessionStart": [cmd("agy", "baseline", 10)]});
    data["ariki-guard"] =
        json!({"PreToolUse": [{"matcher": "run_command", "hooks": [cmd("agy", "pre-tool", 10)]}]});
    data["ariki-edit"] =
        json!({"PostToolUse": [{"matcher": edits, "hooks": [cmd("agy", "post-edit", 60)]}]});
    data["ariki-stop"] = json!({"Stop": [cmd("agy", "stop", 180)]});
}

fn install_agy(root: &Path) -> std::io::Result<String> {
    let path = root.join(".agents/hooks.json");
    let mut data = load_json(&path);
    wire_agy(&mut data);
    write_json(&path, &data)?;
    Ok("agy: hooks in .agents/hooks.json (check with /hooks in agy)".into())
}

fn wire_cursor(data: &mut Value) {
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
        data["hooks"][event] = merge(&data["hooks"][event], entry);
    }
}

fn install_cursor(root: &Path) -> std::io::Result<String> {
    let path = root.join(".cursor/hooks.json");
    let mut data = load_json(&path);
    wire_cursor(&mut data);
    write_json(&path, &data)?;
    Ok(
        "cursor: hooks in .cursor/hooks.json (project level; user level is unreliable in the CLI)"
            .into(),
    )
}

pub fn install(agent: Agent, root: &Path) -> std::io::Result<String> {
    match agent {
        Agent::Claude => install_claude(root),
        Agent::Codex => install_codex(root),
        Agent::Agy => install_agy(root),
        Agent::Cursor => install_cursor(root),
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

#[cfg(test)]
#[path = "wiring_test.rs"]
mod tests;
