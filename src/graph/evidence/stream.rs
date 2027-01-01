//! Validate each scanner row against the requested files and reject malformed streams.
use crate::graph::{Scan, hit};
use serde_json::Value;

pub(super) fn parse(text: &str, files: &[String]) -> Option<Scan> {
    let mut scan = Scan::default();
    for line in text.lines() {
        let row: Value = serde_json::from_str(line).ok()?;
        validate(&row, files)?;
        // Error recovery can emit an unnamed call. Only nonempty names can match.
        scan.add(hit::parse(&row)?);
    }
    Some(scan)
}

fn position(row: &Value, field: &str) -> Option<usize> {
    let n = row["range"][field]["line"].as_u64()?;
    usize::try_from(n).ok()?.checked_add(1)
}

fn validate(row: &Value, files: &[String]) -> Option<()> {
    let file = row["file"].as_str()?;
    let name = row["metaVariables"]["single"]["N"]["text"].as_str()?;
    files.iter().find(|path| *path == file)?;
    let start = position(row, "start")?;
    match row["ruleId"].as_str()? {
        "call" => Some(()),
        "def" if !name.is_empty() => (position(row, "end")? >= start).then_some(()),
        _ => None,
    }
}
