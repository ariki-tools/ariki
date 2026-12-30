//! Compare project registrations with the installer, separately from observed dispatches.
use super::{Agent, hook_file};
use crate::{telemetry::activity::History, util::home};
use serde_json::Value;
mod registration;
mod report;
use registration::registration;
pub(super) use registration::{commands, events};
mod codex;
pub use codex::input::compare as compare_codex_inventory;
pub use codex::outcomes::diagnose as diagnose_codex_events;
pub use codex::outcomes::stream::follow as follow_codex_hooks;
use report::{evidence, history, probe_agent};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod executable;
pub(super) use executable::direct;
mod external;
mod plugins;
mod repair;

mod files;
pub(in crate::wiring) use files::read;
pub(crate) use files::wired;

fn project(root: &Path, agent: Agent, fix: bool, data: &mut Value) -> Result<bool, String> {
    let path = root.join(hook_file(agent));
    match read(&path) {
        Ok(Some(profile)) => *data = profile,
        Ok(None) => {
            println!("  no project file");
            return Ok(false);
        }
        Err(reason) => {
            println!("  {}: {reason}", hook_file(agent));
            return Ok(true);
        }
    }
    let problem = external::check(agent, data, "project");
    if !external::has_ariki(data) {
        println!("  no direct Ariki project registration");
    } else if fix {
        repair::duplicates(&path, agent, data)?
    }
    Ok(problem)
}

mod overlap;
mod scopes;

pub fn report(root: &Path, fix: bool, retired: &[PathBuf]) -> Result<u8, String> {
    if retired.iter().any(|path| !path.is_absolute()) {
        return Err("Use an absolute retired hook path".into());
    }
    let history = history(root)?;
    let mut problem = crate::install::hook_review::report(root);
    if problem && fix {
        return Err("Review Git hook warnings before repairing agent settings.".into());
    }
    let same_root = home().canonicalize().ok().as_deref() == Some(root);
    for agent in Agent::ALL {
        let probe = probe_agent(agent);
        problem |= !probe;
        let (mut user, mut local) = (Value::Null, Value::Null);
        problem |= external::user(&home(), agent, retired, &mut user);
        problem |= project(root, agent, fix, &mut local)?;
        // One file cannot establish a cross-profile match.
        let global = overlap::profile(same_root, &user);
        overlap::report(agent, &local, global);
        problem |= scopes::inspect(agent, &local, global, history.as_ref());
    }
    println!(
        "Client discovery and trust unknown. Review hooks in the client after edits. Third-party execution is unknown."
    );
    Ok(u8::from(problem))
}
