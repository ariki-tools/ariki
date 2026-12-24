//! Compare only direct command handlers in their expected client format.
use super::{Presence, Value};
use crate::wiring::{health::direct, launcher};
fn command_text(handler: &Value) -> Option<&str> {
    match handler.get("type") {
        Some(kind) if kind != "command" => None,
        _ => handler["command"].as_str(),
    }
}

pub(super) struct Expected<'a> {
    target: &'a str,
    nested: bool,
    typed: bool,
}

impl Expected<'_> {
    pub(super) fn classify(&self, nested: bool, handler: &Value) -> Option<Presence> {
        let cmd = command_text(handler)?;
        if direct(cmd) == self.target {
            return Some(self.shape(nested, handler));
        }
        launcher::ambiguous(cmd, self.target).then_some(Presence::Ambiguous)
    }

    fn shape(&self, nested: bool, handler: &Value) -> Presence {
        match (self.nested == nested, self.typed, handler.get("type")) {
            (false, _, _) | (_, true, None) => Presence::Invalid,
            _ => Presence::Custom,
        }
    }
}

pub(super) fn expected_handler<'a>(pointer: &str, group: &'a Value) -> Expected<'a> {
    let nested = group["hooks"].is_array();
    Expected {
        target: crate::wiring::health::commands(group).next().unwrap(),
        nested,
        typed: nested && pointer.starts_with("/hooks/"),
    }
}
