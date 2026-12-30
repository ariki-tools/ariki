//! Read-only comparison of simultaneous Codex hooks/list and manifest snapshots.
//! A slot is a discovery hint, never authorization or evidence of execution.
use super::{Agent, Path, Value, events, hook_file};

pub(super) mod input;
pub(super) mod outcomes;
mod snapshot;
use snapshot::Snapshot;

#[derive(Clone, Copy)]
enum Scope {
    Project,
    User,
}

impl Scope {
    fn name(self) -> &'static str {
        match self {
            Self::Project => "project",
            Self::User => "user",
        }
    }
}

fn state(hook: &Value, command: &Value) -> Option<String> {
    let attribution = match hook.get("command") {
        Some(value) if value == command => "trust",
        Some(_) => return None,
        None => "command unverified, slot trust",
    };
    let enabled = enabled_label(hook)?;
    let trust = trust_label(hook["trustStatus"].as_str()?);
    Some(format!("listed, {enabled}, {attribution}: {trust}"))
}

fn enabled_label(hook: &Value) -> Option<&'static str> {
    hook["enabled"]
        .as_bool()
        .map(|yes| if yes { "enabled" } else { "disabled" })
}

fn trust_label(status: &str) -> &str {
    match status {
        known @ ("trusted" | "managed" | "untrusted" | "modified") => known,
        _ => "unknown",
    }
}

fn indexed(value: &Value) -> impl Iterator<Item = (usize, &Value)> {
    value.as_array().into_iter().flatten().enumerate()
}

fn matches_handler(hook: &Value, target: &Value) -> bool {
    hook["type"] == "command"
        && hook["command"].as_str().map(super::direct).as_deref() == target.as_str()
}

fn slots<'a>(groups: &'a Value, target: &'a Value) -> impl Iterator<Item = (usize, usize)> + 'a {
    indexed(groups).flat_map(move |(group, entry)| {
        indexed(&entry["hooks"])
            .filter(move |(_, h)| matches_handler(h, target))
            .map(move |(index, _)| (group, index))
    })
}

fn outcome(
    snapshot: Option<&Snapshot<'_>>,
    event: &str,
    group: usize,
    index: usize,
    command: &Value,
) -> String {
    snapshot
        .and_then(|s| s.evidence(event, group, index, command))
        .unwrap_or_else(|| "discovery and trust unknown".into())
}

mod display;
use display::describe;

/// Compare an in-memory hooks/list entry with one manifest. No client or file access.
/// Report only fixed labels, slot coordinates, configured seconds and known states.
fn report(root: &Path, scope: Scope, path: &Path, manifest: &Value, result: &Value) -> Vec<String> {
    let source = scope.name();
    let snapshot = Snapshot::new(root, scope, path, result);
    let mut lines = Vec::new();
    for (pointer, event, expected) in events(Agent::Codex) {
        let groups = manifest.pointer(&pointer).unwrap_or(&Value::Null);
        let label = super::report::label(&event);
        for slot in slots(groups, &expected["hooks"][0]["command"]) {
            let (group, index) = slot;
            let handler = &groups[group]["hooks"][index];
            let outcome = outcome(snapshot.as_ref(), &event, group, index, &handler["command"]);
            lines.push(describe(label, source, slot, handler, &outcome));
        }
    }
    lines
}

#[cfg(test)]
#[path = "codex_test.rs"]
mod tests;
