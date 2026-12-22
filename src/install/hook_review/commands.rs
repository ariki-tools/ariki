//! Only repository and worktree settings, including their includes. A user's
//! global Git LFS filter should not raise a warning in every checkout.
pub(super) use super::identity::Settings;
use super::identity::identify;
use super::query::{failed, read};
use std::{io, path::Path};

const PATTERN: &str = r"^(core\.(fsmonitor|sshcommand)|merge\..*\.driver|gpg(\..*)?\.program|credential(\..*)?\.helper|filter\..*\.(clean|smudge|process)|diff\.(external|.*\.(command|textconv)))$";

fn external(entry: &str) -> bool {
    let (key, value) = entry.split_once('\n').unwrap_or((entry, "true"));
    if key != "core.fsmonitor" {
        return !value.is_empty();
    }
    !matches!(
        value.to_ascii_lowercase().as_str(),
        "" | "0" | "1" | "yes" | "no" | "true" | "false" | "on" | "off"
    )
}

fn local_commands(data: &str) -> io::Result<Vec<(&str, &str)>> {
    let mut entries = Vec::new();
    let mut fields = data.split_terminator('\0');
    while let Some(scope) = fields.next() {
        let entry = fields.next().ok_or_else(failed)?;
        if matches!(scope, "local" | "worktree") && external(entry) {
            entries.push((scope, entry));
        }
    }
    Ok(entries)
}

pub(super) fn settings(root: &Path) -> io::Result<Settings> {
    let args = ["config", "--null", "--show-scope", "--get-regexp", PATTERN];
    let Some(bytes) = read(root, &args)? else {
        return Ok(Settings::None);
    };
    let data = std::str::from_utf8(&bytes).map_err(|_| failed())?;
    identify(root, local_commands(data)?)
}

pub(super) fn fingerprint(root: &Path) -> io::Result<Option<String>> {
    match settings(root)? {
        Settings::Eligible(id) => Ok(Some(id)),
        _ => Ok(None),
    }
}
