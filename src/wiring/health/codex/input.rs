//! Never use client-supplied paths to select files to read.
use super::{Agent, Path, Scope, Value, hook_file, report, snapshot};
use crate::util::home;
use std::io::Read;

const LIMIT: u64 = 256 * 1024;
const INVALID: &str =
    "Invalid or incomplete Codex inventory for this checkout. Discovery and trust unknown.";

pub(super) fn decode(input: impl Read) -> Result<Value, String> {
    let mut bytes = Vec::new();
    input
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| INVALID)?;
    if bytes.len() as u64 > LIMIT {
        return Err("Codex inventory exceeds 256 KiB.".into());
    }
    serde_json::from_slice(&bytes).map_err(|_| "Invalid Codex JSON input.".into())
}

pub(super) fn validate<'a>(row: &'a Value, root: &Path) -> Result<&'a [Value], String> {
    let hooks = snapshot::inventory(row, root).ok_or(INVALID)?;
    if !hooks.iter().all(valid) {
        return Err(INVALID.into());
    }
    Ok(hooks)
}

fn valid(hook: &Value) -> bool {
    let fields = [
        "key",
        "source",
        "sourcePath",
        "eventName",
        "handlerType",
        "trustStatus",
    ];
    hook["enabled"].is_boolean()
        && fields
            .iter()
            .all(|key| hook[*key].as_str().is_some_and(|v| !v.is_empty()))
}

/// Compare one checkout entry with the current project and user definitions.
/// The caller must supply a snapshot taken before any configuration change.
pub fn compare(root: &Path, input: impl Read) -> Result<Vec<String>, String> {
    let result = decode(input)?;
    validate(&result, root)?;
    let mut lines = Vec::new();
    let scopes = [(Scope::Project, root.to_owned()), (Scope::User, home())];
    for (scope, dir) in scopes.into_iter().filter(|(_, dir)| dir.is_absolute()) {
        let path = dir.join(hook_file(Agent::Codex));
        if let Some(data) = super::super::read(&path)
            .map_err(|error| format!("{} settings: {error}", scope.name()))?
        {
            lines.extend(report(root, scope, &path, &data, &result));
        }
    }
    Ok(lines)
}
