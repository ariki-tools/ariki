//! Only repository and worktree settings, including their includes. A user's
//! global Git LFS filter should not raise a warning in every checkout.
use super::query::{failed, read};
use sha2::{Digest, Sha256};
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

fn local_commands(data: &str) -> io::Result<Option<String>> {
    let mut digest = Sha256::new();
    let mut found = false;
    let mut fields = data.split_terminator('\0');
    while let Some(scope) = fields.next() {
        let entry = fields.next().ok_or_else(failed)?;
        if matches!(scope, "local" | "worktree") && external(entry) {
            found = true;
            digest.update(scope);
            digest.update([0]);
            digest.update(entry);
            digest.update([0]);
        }
    }
    Ok(found.then(|| format!("{:x}", digest.finalize())))
}

pub(super) fn fingerprint(root: &Path) -> io::Result<Option<String>> {
    let args = ["config", "--null", "--show-scope", "--get-regexp", PATTERN];
    let Some(bytes) = read(root, &args)? else {
        return Ok(None);
    };
    let data = std::str::from_utf8(&bytes).map_err(|_| failed())?;
    let Some(id) = local_commands(data)? else {
        return Ok(None);
    };
    let key = super::store::key(root)?;
    Ok(Some(format!("{:x}", Sha256::digest(format!("{key}{id}")))))
}
