//! Plan changes in memory before writing any selected agent's settings.
use super::{
    Agent, Value, array, defaults, health, invalid, object,
    presence::{self, Presence},
};
use std::io;

fn append(data: &mut Value, pointer: &str, group: Value) -> io::Result<()> {
    // Both components are built-in names from the adapter, never user input.
    let (block, event) = pointer
        .trim_start_matches('/')
        .split_once('/')
        .ok_or_else(invalid)?;
    array(object(data, block)?, event)?.push(group);
    Ok(())
}

pub(super) fn merge(agent: Agent, data: &mut Value) -> io::Result<Vec<String>> {
    let mut review = Vec::new();
    for (pointer, _, group) in health::events(agent) {
        plan_event(data, &pointer, group, &mut review)?;
    }
    prepare_agent(agent, data)?;
    Ok(review)
}

fn prepare_agent(agent: Agent, data: &mut Value) -> io::Result<()> {
    if agent == Agent::Claude {
        defaults::allow_claude_tools(data)?;
    }
    if agent == Agent::Cursor && data["version"].is_null() {
        data["version"] = Value::from(defaults::CURSOR_VERSION);
    }
    Ok(())
}

fn plan_event(
    data: &mut Value,
    pointer: &str,
    group: Value,
    review: &mut Vec<String>,
) -> io::Result<()> {
    let event = pointer.rsplit('/').next().unwrap();
    match presence::inspect(data, pointer, &group) {
        Presence::Default => (),
        Presence::Missing => append(data, pointer, group)?,
        Presence::Invalid => {
            return Err(io::Error::other(format!(
                "{event}: invalid Ariki handler structure"
            )));
        }
        Presence::Ambiguous => {
            return Err(io::Error::other(format!(
                "{event}: use a direct ariki command or a literal absolute path before installing"
            )));
        }
        Presence::Custom | Presence::Duplicate => review.push(event.to_owned()),
    }
    Ok(())
}
