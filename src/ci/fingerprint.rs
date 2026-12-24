//! What can change a verdict without changing the tree or the base: a policy kept out
//! of Git, and the tools installed. A cached pass belongs to one of each.

use crate::config::Config;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;

const TOOLS: [&str; 7] = [
    "km",
    "opengrep",
    "semgrep",
    "trivy",
    "osv-scanner",
    "cargo-deny",
    "mise",
];

// Path, size and modification time tell an upgrade or removal apart without running it.
fn installed(name: &str) -> Option<impl Hash> {
    let paths = std::env::var_os("PATH")?;
    let found = std::env::split_paths(&paths)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())?;
    let meta = std::fs::metadata(&found).ok()?;
    Some((found, meta.len(), meta.modified().ok()))
}

pub(super) fn fingerprint(root: &Path, cfg: &Config) -> u64 {
    let mut hash = DefaultHasher::new();
    format!("{cfg:?}").hash(&mut hash);
    std::fs::read(root.join(".kimun.toml")).ok().hash(&mut hash);
    for tool in TOOLS {
        installed(tool).hash(&mut hash);
    }
    hash.finish()
}

#[cfg(test)]
#[path = "fingerprint_test.rs"]
mod tests;
