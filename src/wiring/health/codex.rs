//! Read-only comparison of simultaneous Codex hooks/list and manifest snapshots.
//! A slot is a discovery hint, never authorization or evidence of execution.
use super::{Agent, Path, Value, events, hook_file};

pub(super) mod input;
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

fn state(hook: &Value) -> Option<String> {
    let enabled = if hook["enabled"].as_bool()? {
        "enabled"
    } else {
        "disabled"
    };
    let trust = match hook["trustStatus"].as_str()? {
        known @ ("trusted" | "managed" | "untrusted" | "modified") => known,
        _ => "unknown",
    };
    Some(format!("listed, {enabled}, trust: {trust}"))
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

fn outcome(snapshot: Option<&Snapshot<'_>>, event: &str, group: usize, index: usize) -> String {
    snapshot
        .and_then(|s| s.evidence(event, group, index))
        .unwrap_or_else(|| "discovery and trust unknown".into())
}

/// Compare an in-memory hooks/list entry with one manifest. No client or file access.
/// Only fixed labels, numeric coordinates and allowlisted states leave the snapshot.
fn report(root: &Path, scope: Scope, path: &Path, manifest: &Value, result: &Value) -> Vec<String> {
    let source = scope.name();
    let snapshot = Snapshot::new(root, scope, path, result);
    let mut lines = Vec::new();
    for (pointer, event, expected) in events(Agent::Codex) {
        let groups = manifest.pointer(&pointer).unwrap_or(&Value::Null);
        let label = super::report::label(&event);
        for (group, index) in slots(groups, &expected["hooks"][0]["command"]) {
            let outcome = outcome(snapshot.as_ref(), &event, group, index);
            lines.push(format!("{label} ({source} {group}/{index}): {outcome}"));
        }
    }
    lines
}

#[cfg(test)]
#[path = "codex_test.rs"]
mod tests;
