//! Recognize literal executable paths only. Never invoke a shell.
use std::{os::unix::fs::PermissionsExt, path::Path};

pub(super) fn simple_path(command: &str) -> Option<&Path> {
    let path = command
        .strip_prefix('\'')
        .and_then(|s| s.strip_suffix('\''))
        .unwrap_or(command);
    if path.contains(['\'', '"', '$', ';', '|', '&', '>', '<', '`', '*', '?', '\\']) {
        return None;
    }
    if path == command && path.contains(char::is_whitespace) {
        return None;
    }
    Path::new(path).is_absolute().then_some(Path::new(path))
}

fn executable(command: &str) -> Option<&Path> {
    simple_path(command).or_else(|| simple_path(command.split_whitespace().next()?))
}

pub(crate) fn direct(command: &str) -> &str {
    let program = command.split_whitespace().next().unwrap_or_default();
    simple_path(program)
        .filter(|path| path.ends_with("ariki"))
        .and_then(|path| path.parent())
        .and_then(|parent| command.strip_prefix(parent.to_str()?))
        .map(|name| name.trim_start_matches('/'))
        .unwrap_or(command)
}

pub(super) fn unavailable(command: &str) -> bool {
    executable(command).is_some_and(|path| !is_executable(path))
}

fn is_executable(path: &Path) -> bool {
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
