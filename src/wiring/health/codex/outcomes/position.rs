//! Parse only numeric slots in the known Codex JSON key format.
use super::Value;

fn token(event: &str) -> String {
    let mut name = String::new();
    for c in event.chars() {
        if c.is_ascii_uppercase() {
            name.push('_');
        }
        name.push(c.to_ascii_lowercase());
    }
    name
}

pub(super) fn coordinates(row: &Value, event: &str) -> Option<String> {
    let path = row["sourcePath"].as_str()?;
    if !path.starts_with('/') || !path.ends_with("/hooks.json") {
        return None;
    }
    let prefix = format!("{path}:{}:", token(event));
    let key = row["key"].as_str()?.strip_prefix(&prefix)?;
    let (group, handler) = key.split_once(':')?;
    let group = group.parse::<u32>().ok()?;
    let handler = handler.parse::<u32>().ok()?;
    (key == format!("{group}:{handler}")).then(|| format!("{group}/{handler}"))
}

#[cfg(test)]
#[path = "position_test.rs"]
mod tests;
