//! Equal command text and matcher are a review hint, never proof of two executions.
use super::{Agent, Value};
use std::collections::HashMap;

const EVENTS: &[&str] = &[
    "PreToolUse",
    "PostToolUse",
    "Stop",
    "SessionStart",
    "SessionEnd",
    "UserPromptSubmit",
    "PreCompact",
    "PostCompact",
    "PermissionRequest",
    "SubagentStart",
    "SubagentStop",
    "Notification",
    "Interrupt",
    "PreModelRequest",
    "PostModelRequest",
];

fn indexed(data: &Value) -> impl Iterator<Item = (usize, &Value)> {
    data.as_array().into_iter().flatten().enumerate()
}

fn command(entry: &Value) -> Option<&str> {
    if entry["type"] != "command" {
        return None;
    }
    entry["command"].as_str().filter(|s| !s.trim().is_empty())
}

type Signature<'a> = (Option<&'a str>, &'a str);

fn slots<'a>(
    scope: &'static str,
    groups: &'a Value,
) -> impl Iterator<Item = (Signature<'a>, String)> {
    indexed(groups).flat_map(move |(group, entry)| {
        indexed(&entry["hooks"]).filter_map(move |(index, handler)| {
            let matcher = match entry.get("matcher") {
                Some(value) => Some(value.as_str()?),
                None => None,
            };
            let key = (matcher, command(handler)?);
            Some((key, format!("{scope} {group}/{index}")))
        })
    })
}

fn repeats(project: &Value, user: &Value) -> Vec<String> {
    let mut seen = HashMap::new();
    let mut hints = vec![];
    let all = slots("project", project).chain(slots("user", user));
    for (key, slot) in all {
        if let Some(previous) = seen.insert(key, slot.clone()) {
            hints.push(format!("{previous} and {slot}"));
        }
    }
    hints
}

fn show(event: &str, hits: &[String]) {
    let Some(first) = hits.first() else { return };
    let count = hits.len();
    println!(
        "  {event}: matching command and matcher at {first} (additional registrations: {count}). Review the registrations before removing anything. Execution unknown."
    );
}

pub(super) fn profile(same_root: bool, user: &Value) -> &Value {
    if same_root { &Value::Null } else { user }
}

pub(super) fn report(agent: Agent, local: &Value, user: &Value) {
    if !matches!(agent, Agent::Claude | Agent::Codex) {
        return;
    }
    for event in EVENTS {
        let hits = repeats(&local["hooks"][*event], &user["hooks"][*event]);
        show(event, &hits);
    }
}

#[cfg(test)]
#[path = "overlap_test.rs"]
mod tests;
