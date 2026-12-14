//! Automatic runs need the person's say-so, once per clone: a run by hand leaves a mark in
//! `.git`, which nothing committed can set.

use super::store::base;
use crate::util::now;
use std::path::Path;

/// Automatic runs (a commit, a session start) need the person's first run in this clone:
/// what the repository commits cannot start its own toolchain alone.
pub fn trusted(root: &Path) -> bool {
    base(root).join("trusted").is_file()
}

pub fn trust(root: &Path) {
    let _ = std::fs::create_dir_all(base(root));
    let _ = std::fs::write(base(root).join("trusted"), now().to_string());
}

#[cfg(test)]
#[path = "trust_test.rs"]
mod tests;
