//! Project only the immutable identity fields of a synchronous notification.
use super::{INVALID, Value};
use serde::Deserialize;

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct Position {
    event_name: String,
    source: Option<String>,
    source_path: String,
    scope: Scope,
    handler_type: String,
    display_order: u64,
    started_at: i64,
}

#[derive(PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Scope {
    Thread,
    Turn,
}

#[derive(PartialEq)]
pub(super) struct Start {
    turn: Option<String>,
    position: Position,
}

pub(super) fn id(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 256)
        .ok_or_else(|| INVALID.into())
}

pub(super) fn is_completion(message: &Value, run: &Value) -> Result<bool, String> {
    if run["executionMode"] != "sync" {
        return Err(INVALID.into());
    }
    match (message["method"].as_str(), run["status"].as_str()) {
        (Some("hook/started"), Some("running")) => Ok(false),
        (Some("hook/completed"), Some("failed" | "completed" | "blocked" | "stopped")) => Ok(true),
        _ => Err(INVALID.into()),
    }
}

pub(super) fn start(params: &Value) -> Result<Start, String> {
    let turn = match &params["turnId"] {
        Value::Null => None,
        value => Some(id(value)?.to_string()),
    };
    let position = Position::deserialize(&params["run"]).map_err(|_| INVALID)?;
    Ok(Start { turn, position })
}

#[cfg(test)]
#[path = "notification_test.rs"]
mod tests;
