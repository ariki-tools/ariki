//! Append missing hook commands without moving or rewriting reviewed handlers.

mod defaults;
pub mod health;
use crate::adapters::Agent;
pub use defaults::hook_file;
use defaults::{claude_events, codex_events, wire_agy, wire_cursor};
use serde_json::{Value, json};
use std::{fs, io, path::Path};

pub fn load_json(path: &Path) -> Value {
    let Ok(text) = fs::read_to_string(path) else {
        return json!({});
    };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let backup = path.with_extension(format!("json.bak-{}", crate::util::now() as u64));
        let _ = fs::copy(path, backup);
        json!({})
    })
}

pub fn write_json(path: &Path, data: &Value) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(data).unwrap_or_default();
    fs::write(path, text + "\n")
}

fn commands(group: &Value) -> impl Iterator<Item = &str> {
    std::iter::once(group)
        .chain(group["hooks"].as_array().into_iter().flatten())
        .filter(|h| h.get("type").is_none_or(|kind| kind == "command"))
        .filter_map(|h| h["command"].as_str())
}

mod launcher;
use launcher::contains_handler;

fn invalid() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "unexpected hook settings structure",
    )
}

fn object<'a>(data: &'a mut Value, key: &str) -> io::Result<&'a mut Value> {
    let child = data
        .as_object_mut()
        .ok_or_else(invalid)?
        .entry(key)
        .or_insert_with(|| json!({}));
    child.is_object().then_some(child).ok_or_else(invalid)
}

fn array<'a>(data: &'a mut Value, key: &str) -> io::Result<&'a mut Vec<Value>> {
    data.as_object_mut()
        .ok_or_else(invalid)?
        .entry(key)
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .ok_or_else(invalid)
}

fn append_missing(entries: &mut Vec<Value>, group: &Value) -> io::Result<()> {
    let target = commands(group).next().ok_or_else(invalid)?;
    if !contains_handler(entries, target)? {
        entries.push(group.clone());
    }
    Ok(())
}

fn append_events(events: &mut Value, defaults: &Value) -> io::Result<()> {
    for (event, groups) in defaults.as_object().ok_or_else(invalid)? {
        let entries = array(events, event)?;
        append_missing(entries, &groups[0])?;
    }
    Ok(())
}

fn read_settings(path: &Path) -> io::Result<Value> {
    if path.ancestors().take(2).any(Path::is_symlink) {
        return Err(io::Error::other("refusing to update linked hook settings"));
    }
    let original: Value = match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(e),
    };
    original.is_object().then_some(original).ok_or_else(invalid)
}

fn update(agent: Agent, root: &Path, apply: bool) -> io::Result<()> {
    let path = root.join(hook_file(agent));
    let original = read_settings(&path)?;
    let mut data = original.clone();
    defaults::merge(agent, &mut data)?;
    if !apply {
        return Ok(());
    }
    if data != original {
        write_json(&path, &data)?;
    }
    Ok(())
}

fn checked_update(agent: Agent, root: &Path, apply: bool) -> io::Result<()> {
    update(agent, root, apply)
        .map_err(|error| io::Error::new(error.kind(), format!("{}: {error}", hook_file(agent))))
}

/// Validate every selected manifest before scaffolding. Re-read at write time.
pub(crate) fn preflight(agents: &[Agent], root: &Path) -> io::Result<()> {
    agents
        .iter()
        .try_for_each(|&agent| checked_update(agent, root, false))
}

pub fn install(agent: Agent, root: &Path) -> io::Result<String> {
    checked_update(agent, root, true)?;
    Ok(format!(
        "{}. Review custom matchers and duplicates with ariki doctor --hooks.",
        defaults::message(agent)
    ))
}

#[cfg(test)]
#[path = "wiring_test.rs"]
mod tests;
