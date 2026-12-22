//! Bind an approval to a single checkout and the ordered, scoped Git records.
use sha2::{Digest, Sha256};
use std::{io, path::Path};
// An unchanged setting can point to different code after checkout. Keep path
// references and shell expressions out of persistent approvals.
fn simple(entry: &str) -> bool {
    let Some((_, value)) = entry.split_once('\n') else {
        return false;
    };
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" _-%+".contains(&b))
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
    if entries.iter().any(|(_, value)| !simple(value)) {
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
