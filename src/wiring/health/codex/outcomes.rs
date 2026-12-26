//! Redact client notifications before reporting. No launch, storage or client access.
use super::{Path, Value, input};
use std::io::Read;

mod candidate;
mod position;
pub(crate) mod stream;

const INVALID: &str = "Supply one inventory and 1 to 256 hook/completed events.";
const EVENTS: &[&str] = &[
    "preToolUse",
    "postToolUse",
    "sessionStart",
    "sessionEnd",
    "stop",
    "permissionRequest",
    "preCompact",
    "postCompact",
    "userPromptSubmit",
    "subagentStart",
    "subagentStop",
    "interrupt",
    "preModelRequest",
    "postModelRequest",
];

fn label<'a>(value: &Value, choices: &'a [&str]) -> &'a str {
    choices
        .iter()
        .copied()
        .find(|s| value == *s)
        .unwrap_or("unknown")
}

fn number(value: &Value) -> String {
    value
        .as_u64()
        .map(|n| n.to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn exit_code(run: &Value) -> Option<u8> {
    if run["status"] != "failed" {
        return None;
    }
    let mut errors = run["entries"]
        .as_array()?
        .iter()
        .filter(|e| e["kind"] == "error");
    let text = errors.next()?["text"].as_str()?;
    let digits = text.strip_prefix("hook exited with code ")?;
    let code = digits.parse::<u8>().ok()?;
    (code > 0 && code.to_string() == digits && errors.next().is_none()).then_some(code)
}

fn summarize(message: &Value, hooks: &[Value]) -> Result<String, String> {
    let run = &message["params"]["run"];
    if message["method"] != "hook/completed" || !run.is_object() {
        return Err(INVALID.into());
    }
    let event = label(&run["eventName"], EVENTS);
    let source = label(&run["source"], &["project", "user", "plugin", "system"]);
    let status = label(
        &run["status"],
        &["completed", "blocked", "failed", "stopped"],
    );
    let order = number(&run["displayOrder"]);
    let duration = number(&run["durationMs"]);
    let code = exit_code(run).map_or("unknown".into(), |n| n.to_string());
    let slot = candidate::slot(run, hooks, event, source).unwrap_or_else(|| "unknown".into());
    Ok(format!(
        "{event} · {source} order {order} · {status} · duration_ms {duration} · reported_exit {code} · candidate {slot}"
    ))
}

pub fn diagnose(root: &Path, stream: impl Read) -> Result<Vec<String>, String> {
    let data = input::decode(stream)?;
    let hooks = input::validate(&data["inventory"], root)?;
    let events = data["events"].as_array().ok_or(INVALID)?;
    if !(1..=256).contains(&events.len()) {
        return Err(INVALID.into());
    }
    events
        .iter()
        .map(|message| summarize(message, hooks))
        .collect()
}

#[cfg(test)]
#[path = "outcomes_test.rs"]
mod tests;
