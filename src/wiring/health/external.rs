//! Look only at hook command fields. Never evaluate a command or echo its contents.
use super::{Agent, Path, Value, commands, read};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

pub(super) fn groups(data: &Value) -> impl Iterator<Item = &Value> {
    let top = data.as_object().into_iter().flat_map(|map| map.values());
    top.flat_map(|v| v.as_object().into_iter().flat_map(|m| m.values()))
        .flat_map(|v| v.as_array().into_iter().flatten())
}

pub(super) fn has_ariki(data: &Value) -> bool {
    groups(data)
        .flat_map(commands)
        .any(|cmd| cmd.starts_with("ariki hook "))
}

fn simple_path(command: &str) -> Option<&Path> {
    let path = command
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .unwrap_or(command);
    if path.contains(['\'', '"', '$', ';', '|', '&', '>', '<', '`', '*', '?', '\\']) {
        return None;
    }
    if path == command && path.contains(char::is_whitespace) {
        return None;
    }
    Path::new(path).is_absolute().then_some(Path::new(path))
}

fn unavailable(command: &str) -> bool {
    let Some(path) = simple_path(command) else {
        return false;
    };
    !path
        .metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

pub(super) fn check(agent: Agent, data: &Value, scope: &str) -> bool {
    let count = groups(data)
        .flat_map(commands)
        .filter(|c| unavailable(c))
        .count();
    if count == 0 {
        return false;
    }
    println!(
        "  {scope} {}: {count} absolute hook paths missing or not executable",
        super::hook_file(agent)
    );
    true
}

fn retired_paths(data: &Value, retired: &[PathBuf]) -> bool {
    let paths = groups(data).flat_map(commands).filter_map(simple_path);
    let distinct: std::collections::HashSet<_> = paths
        .filter(|p| retired.iter().any(|item| item == p))
        .collect();
    if distinct.is_empty() {
        return false;
    }
    println!(
        "  {} retired user hook paths still registered",
        distinct.len()
    );
    true
}

pub(super) fn user(home: &Path, agent: Agent, retired: &[PathBuf]) -> bool {
    if !home.is_absolute() || !matches!(agent, Agent::Claude | Agent::Codex) {
        return false;
    }
    let data = match read(&home.join(super::hook_file(agent))) {
        Ok(Some(data)) => data,
        Ok(None) => return false,
        Err(reason) => {
            println!("  user settings: {reason}");
            return true;
        }
    };
    let bad = check(agent, &data, "user") | retired_paths(&data, retired);
    super::plugins::warning(home, agent, &data) || bad
}
