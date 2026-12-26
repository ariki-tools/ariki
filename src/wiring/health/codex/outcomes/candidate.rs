//! Display order is meaningful only within the supplied snapshot.
use super::Value;

fn same_position(row: &Value, run: &Value) -> bool {
    let fields = ["source", "sourcePath", "eventName", "displayOrder"];
    fields.iter().all(|field| row[*field] == run[*field])
}

use super::position::coordinates;

fn trusted(row: &Value) -> bool {
    let state = row["trustStatus"].as_str();
    row["enabled"] == true
        && matches!(state, Some("trusted" | "managed"))
        && row["handlerType"] == "command"
}

fn unique<'a>(hooks: &'a [Value], run: &Value) -> Option<&'a Value> {
    let mut rows = hooks.iter().filter(|row| same_position(row, run));
    let row = rows.next()?;
    if rows.next().is_some() || !trusted(row) {
        return None;
    }
    let count = hooks.iter().filter(|h| h["key"] == row["key"]).count();
    (count == 1).then_some(row)
}

pub(super) fn slot(run: &Value, hooks: &[Value], event: &str, source: &str) -> Option<String> {
    if event == "unknown"
        || !matches!(source, "project" | "user")
        || run["handlerType"] != "command"
    {
        return None;
    }
    run["displayOrder"].as_u64()?;
    let row = unique(hooks, run)?;
    coordinates(row, event)
}

#[cfg(test)]
#[path = "candidate_test.rs"]
mod tests;
