//! Check the effective configuration, including inherited and worktree-specific entries.
use super::{HOOKS, Path, command, git_output, io};

pub(crate) fn entries(root: &Path) -> io::Result<String> {
    super::super::hook_review::git::config(root, r"^hook\.")
}

pub(crate) fn pairs(data: &str) -> impl Iterator<Item = (&str, &str)> {
    data.split_terminator('\0')
        .map(|record| record.split_once('\n').unwrap_or((record, "")))
}

fn field(data: &str, key: &str, expected: &str) -> Option<bool> {
    let mut values = pairs(data).filter(|(k, _)| *k == key).map(|(_, v)| v);
    let first = values.next()?;
    Some(first == expected && values.next().is_none())
}

fn enabled(data: &str, name: &str) -> Option<bool> {
    let key = format!("hook.{name}.enabled");
    let mut values = pairs(data).filter(|(k, _)| *k == key);
    let (_, value) = values.next()?;
    Some(
        matches!(
            value.to_ascii_lowercase().as_str(),
            "true" | "yes" | "on" | "1"
        ) && values.next().is_none(),
    )
}

pub(in crate::install) fn matches(data: &str, event: &str, name: &str) -> Option<bool> {
    let target = field(data, &format!("hook.{name}.event"), event);
    let cmd = field(data, &format!("hook.{name}.command"), &command(event));
    let enabled = enabled(data, name);
    match (target, cmd, enabled) {
        (None, None, None) => None,
        (Some(true), Some(true), None | Some(true)) => Some(true),
        _ => Some(false),
    }
}

pub(crate) fn conflict(data: &str) -> bool {
    HOOKS
        .iter()
        .any(|(event, name)| matches(data, event, name) == Some(false))
}

pub(super) fn intact(root: &Path) -> bool {
    entries(root).is_ok_and(|data| {
        HOOKS
            .iter()
            .all(|(event, name)| matches(&data, event, name) == Some(true))
    })
}

mod write;
pub(super) use write::install;
