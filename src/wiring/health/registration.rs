//! Derive the expected JSON pointers and command groups from the installer.
use super::Agent;
use serde_json::{Value, json};
fn expected(agent: Agent) -> Value {
    let mut data = json!({});
    match agent {
        Agent::Claude => data["hooks"] = crate::wiring::claude_events(),
        Agent::Codex => data["hooks"] = crate::wiring::codex_events(),
        Agent::Agy => crate::wiring::wire_agy(&mut data),
        Agent::Cursor => crate::wiring::wire_cursor(&mut data),
    }
    data
}

fn location<'a>(agent: Agent, key: &str, entries: &'a Value) -> (String, &'a Value) {
    if agent == Agent::Agy {
        let (name, list) = entries.as_object().unwrap().iter().next().unwrap();
        return (format!("/{key}/{name}"), &list[0]);
    }
    (format!("/hooks/{key}"), &entries[0])
}

pub(in crate::wiring) fn events(agent: Agent) -> Vec<(String, String, Value)> {
    let data = expected(agent);
    let groups = if agent == Agent::Agy {
        &data
    } else {
        &data["hooks"]
    };
    let mut out = vec![];
    for (key, entries) in groups.as_object().into_iter().flatten() {
        let (pointer, group) = location(agent, key, entries);
        let command = commands(group).next().unwrap();
        out.push((
            pointer,
            command.split_whitespace().last().unwrap().to_owned(),
            group.clone(),
        ));
    }
    out
}

pub(in crate::wiring) fn commands(group: &Value) -> impl Iterator<Item = &str> {
    std::iter::once(group)
        .chain(group["hooks"].as_array().into_iter().flatten())
        .filter_map(|entry| entry["command"].as_str())
}

pub(super) fn registration(data: &Value, pointer: &str, group: &Value) -> &'static str {
    use crate::wiring::presence::{Presence, inspect};
    match inspect(data, pointer, group) {
        Presence::Missing => "missing",
        Presence::Default => "registered",
        Presence::Custom => "custom settings (review)",
        Presence::Duplicate => "duplicate",
        Presence::Invalid => "invalid handler (review)",
        Presence::Ambiguous => "ambiguous launcher (review)",
    }
}
