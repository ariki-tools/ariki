//! Bind an approval to a single checkout and the ordered, scoped Git records.
use sha2::{Digest, Sha256};
use std::{io, path::Path};

// Syntax alone cannot tell whether an interpreter will read a checkout script.
// These are eligible for human review, never automatically approved.
fn eligible(entry: &str) -> bool {
    matches!(
        entry,
        "filter.lfs.process\ngit-lfs filter-process"
            | "filter.lfs.process\ngit-lfs filter-process --skip"
            | "filter.lfs.clean\ngit-lfs clean -- %f"
            | "filter.lfs.smudge\ngit-lfs smudge -- %f"
            | "filter.lfs.smudge\ngit-lfs smudge --skip -- %f"
            | "core.sshcommand\nssh"
            | "gpg.program\ngpg"
            | "gpg.openpgp.program\ngpg"
    )
}

pub(super) enum Settings {
    None,
    ReviewOnly,
    Eligible(String),
}

pub(super) fn identify(root: &Path, entries: Vec<(&str, &str)>) -> io::Result<Settings> {
    if entries.is_empty() {
        return Ok(Settings::None);
    }
    if entries.iter().any(|(_, value)| !eligible(value)) {
        return Ok(Settings::ReviewOnly);
    }
    let mut digest = Sha256::new();
    digest.update(super::store::key(root)?);
    for (scope, entry) in entries {
        digest.update(scope);
        digest.update([0]);
        digest.update(entry);
        digest.update([0]);
    }
    Ok(Settings::Eligible(format!("{:x}", digest.finalize())))
}
