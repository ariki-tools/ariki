//! Recognize literal commands without expanding shell expressions.
use super::{Value, commands, io};

pub(super) fn contains_handler(entries: &[Value], target: &str) -> io::Result<bool> {
    let handlers = || entries.iter().flat_map(commands);
    if handlers().any(|cmd| super::health::direct(cmd) == target) {
        return Ok(true);
    }
    if handlers().any(|cmd| custom_launcher(cmd, target)) {
        return Err(io::Error::other(
            "use a direct ariki command or a literal absolute path before installing",
        ));
    }
    Ok(false)
}

fn custom_launcher(command: &str, target: &str) -> bool {
    target
        .strip_prefix("ariki")
        .and_then(|args| command.trim().strip_suffix(args))
        .is_some_and(looks_like_path)
}

fn looks_like_path(program: &str) -> bool {
    let path = program.trim_matches(['\'', '"']);
    path.ends_with("/ariki") || path.ends_with(" ariki)") || path.starts_with("env ")
}
