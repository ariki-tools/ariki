//! Add missing registrations and verify the result through Git.
use super::{HOOKS, Path, command, entries, git_output, intact, io, matches};

fn set(root: &Path, key: &str, value: &str) -> io::Result<()> {
    let out = git_output(&["config", "--local", "--add", key, value], root, 10);
    if out.ok() {
        Ok(())
    } else {
        Err(io::Error::other(
            "Cannot write Git hooks. Review git config and run ariki doctor --hooks.",
        ))
    }
}

pub(in crate::install::githooks) fn install(root: &Path) -> io::Result<()> {
    let data = entries(root)?;
    for (event, name) in HOOKS {
        if matches(&data, event, name).is_some() {
            continue;
        }
        // Never attach an event before the intended command has been written.
        set(root, &format!("hook.{name}.command"), &command(event))?;
        set(root, &format!("hook.{name}.event"), event)?;
    }
    if !intact(root) {
        return Err(io::Error::other(
            "Incomplete Git hook installation. Review ariki doctor --hooks.",
        ));
    }
    Ok(())
}
