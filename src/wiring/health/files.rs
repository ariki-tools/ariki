//! Diagnostics never use the installer's recovery path for a malformed profile.
use super::{Agent, Path, Value, events, hook_file, registration};
use std::fs;

pub(in crate::wiring) fn read(path: &Path) -> Result<Option<Value>, String> {
    let info = match fs::metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        other => other.map_err(|_| "cannot inspect file")?,
    };
    parse_file(path, info).map(Some)
}

fn parse_file(path: &Path, info: fs::Metadata) -> Result<Value, String> {
    if !info.is_file() || info.len() > 4 * 1024 * 1024 {
        return Err("expected a regular file up to 4 MiB".into());
    }
    let bytes = fs::read(path).map_err(|_| "unreadable file")?;
    let data: Value = serde_json::from_slice(&bytes).map_err(|_| "invalid JSON")?;
    data.is_object()
        .then_some(data)
        .ok_or_else(|| "expected a JSON object".into())
}

pub(crate) fn wired(agent: Agent, root: &Path) -> bool {
    let Ok(Some(data)) = read(&root.join(hook_file(agent))) else {
        return false;
    };
    events(agent).iter().all(|(pointer, _, group)| {
        matches!(
            registration(&data, pointer, group),
            "registered" | "custom settings (review)"
        )
    })
}
