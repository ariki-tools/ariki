//! Look only at hook command fields. Never evaluate a command or echo its contents.
use super::executable::{direct, simple_path, unavailable};
use super::{Agent, Path, Value, commands, read};
use std::path::PathBuf;

pub(super) fn groups(data: &Value) -> impl Iterator<Item = &Value> {
    let top = data.as_object().into_iter().flat_map(|map| map.values());
    top.flat_map(|v| v.as_object().into_iter().flat_map(|m| m.values()))
        .flat_map(|v| v.as_array().into_iter().flatten())
}

pub(super) fn has_ariki(data: &Value) -> bool {
    groups(data)
        .flat_map(commands)
        .any(|cmd| direct(cmd).starts_with("ariki hook "))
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

pub(super) fn user(home: &Path, agent: Agent, retired: &[PathBuf], user: &mut Value) -> bool {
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
    let warning = super::plugins::warning(home, agent, &data);
    *user = data;
    warning || bad
}
