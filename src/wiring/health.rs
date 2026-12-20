//! Compare project registrations with the installer, separately from observed dispatches.
use super::{Agent, hook_file};
use crate::{telemetry::activity::History, util::home};
use serde_json::Value;
mod registration;
mod report;
use registration::{commands, events, registration};
use report::{evidence, history, probe_agent};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod external;
mod plugins;
mod repair;

mod files;
use files::read;
pub(crate) use files::wired;

fn inspect(agent: Agent, data: &Value, history: Option<&History>) -> bool {
    let mut problem = false;
    for (pointer, event, group) in events(agent) {
        let state = registration(data, &pointer, &group);
        let activity = evidence(history, agent, &event);
        println!("  {event}: {state} · {activity}");
        problem |= matches!(state, "missing" | "duplicate");
    }
    problem
}

fn project(
    root: &Path,
    agent: Agent,
    history: Option<&History>,
    fix: bool,
) -> Result<bool, String> {
    let path = root.join(hook_file(agent));
    let mut data = match read(&path) {
        Ok(Some(data)) => data,
        Ok(None) => {
            println!("  no project file");
            return Ok(false);
        }
        Err(reason) => {
            println!("  {}: {reason}", hook_file(agent));
            return Ok(true);
        }
    };
    let external = external::check(agent, &data, "project");
    if !external::has_ariki(&data) {
        println!("  no Ariki registration");
        return Ok(external);
    }
    if fix {
        repair::duplicates(&path, agent, &mut data)?
    }
    Ok(inspect(agent, &data, history) || external)
}

pub fn report(root: &Path, fix: bool, retired: &[PathBuf]) -> Result<u8, String> {
    if retired.iter().any(|path| !path.is_absolute()) {
        return Err("Use an absolute retired hook path".into());
    }
    let history = history(root)?;
    let mut problem = false;
    for agent in Agent::ALL {
        let probe = probe_agent(agent);
        problem |= !probe;
        problem |= external::user(&home(), agent, retired);
        problem |= project(root, agent, history.as_ref(), fix)?;
    }
    println!("Check client trust and restart after edits. Third-party execution is unknown.");
    Ok(u8::from(problem))
}
