//! What can change a verdict without changing the tree or the base: a policy kept out
//! of Git, and the tools installed. A cached pass belongs to one of each.

use crate::config::Config;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

const TOOLS: [&str; 7] = [
    "km",
    "opengrep",
    "semgrep",
    "trivy",
    "osv-scanner",
    "cargo-deny",
    "mise",
];

// A non-executable file may shadow a later candidate for discovery but
// execution can continue searching PATH. Track every candidate without running it.
fn installed(path: PathBuf) -> Option<impl Hash> {
    let meta = path.metadata().ok()?;
    #[cfg(unix)]
    let identity = {
        use std::os::unix::fs::MetadataExt;
        (
            meta.dev(),
            meta.ino(),
            meta.mode(),
            meta.ctime(),
            meta.ctime_nsec(),
        )
    };
    #[cfg(not(unix))]
    let identity = meta.permissions().readonly();
    Some((path, meta.len(), meta.modified().ok(), identity))
}

pub(super) fn fingerprint(root: &Path, cfg: &Config) -> u64 {
    let mut hash = DefaultHasher::new();
    format!("{cfg:?}").hash(&mut hash);
    for name in [".ariki.toml", ".kimun.toml"] {
        std::fs::read(root.join(name)).ok().hash(&mut hash);
    }
    let paths = std::env::var_os("PATH").unwrap_or_default();
    let candidates = std::env::split_paths(&paths)
        .map(|dir| root.join(dir))
        .flat_map(|dir| TOOLS.map(|tool| dir.join(tool)));
    for scanner in candidates.filter_map(installed) {
        scanner.hash(&mut hash);
    }
    hash.finish()
}

// Like the HEAD check, compare both endpoints before reporting or saving a pass.
pub(super) fn verify(root: &Path, cfg: &Config, expected: u64) -> Result<(), String> {
    if fingerprint(root, cfg) != expected {
        return Err("CI inputs changed during checks. Run ariki ci again.".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "fingerprint_test.rs"]
mod tests;
