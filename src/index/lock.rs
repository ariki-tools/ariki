//! One index run at a time: a lock file taken in one step, holding when it was taken.

use super::store::base;
use crate::util::now;
use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

/// A lock older than this belongs to a run that died: longer than any run is allowed.
pub(super) const STALE_SECS: f64 = 6.0 * 3600.0;

/// Held while a run lasts; dropped, it frees the lock.
pub struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn stale(path: &Path) -> bool {
    let at = std::fs::read_to_string(path).ok();
    let at = at.and_then(|t| t.trim().parse::<f64>().ok());
    at.is_none_or(|at| now() - at > STALE_SECS)
}

/// Take the lock in one step, unless another run holds it; a stale one is taken over.
pub fn lock(root: &Path) -> Option<Lock> {
    let path = base(root).join("lock");
    let _ = std::fs::create_dir_all(base(root));
    if path.exists() && stale(&path) {
        let _ = std::fs::remove_file(&path);
    }
    let created = OpenOptions::new().write(true).create_new(true).open(&path);
    std::io::Write::write_all(&mut created.ok()?, now().to_string().as_bytes()).ok()?;
    Some(Lock(path))
}

#[cfg(test)]
#[path = "lock_test.rs"]
mod tests;
