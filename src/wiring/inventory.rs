//! Inspect the installer targets without installing a client or creating a backup.
use super::{
    Agent, health, hook_file,
    presence::{self, Presence},
};
use std::path::Path;

#[derive(Default)]
pub(crate) struct State {
    pub detected: bool,
    pub uncertain: bool,
    pub missing: Vec<String>,
}

impl State {
    pub fn unknown() -> Self {
        Self {
            uncertain: true,
            ..Self::default()
        }
    }

    pub fn record(&mut self, id: String, found: Option<bool>) {
        match found {
            Some(true) => self.detected = true,
            Some(false) => self.missing.push(id),
            None => self.uncertain = true,
        }
    }
}

pub(crate) fn inspect(root: &Path, agent: Agent) -> State {
    let path = root.join(hook_file(agent));
    if path.ancestors().take(2).any(Path::is_symlink) {
        return State::unknown();
    }
    match health::read(&path) {
        Ok(Some(data)) => registrations(agent, &data),
        Ok(None) => State::default(),
        Err(_) => State::unknown(),
    }
}

fn registrations(agent: Agent, data: &super::Value) -> State {
    let mut state = State::default();
    for (pointer, id, group) in health::events(agent) {
        state.record(id, canonical(presence::inspect(data, &pointer, &group)));
    }
    state
}

fn canonical(registration: Presence) -> Option<bool> {
    match registration {
        Presence::Default => Some(true),
        Presence::Missing => Some(false),
        _ => None,
    }
}
