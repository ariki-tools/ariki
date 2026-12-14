//! One index run at a time: a lock file taken in one step, holding when it was taken.

use super::store::base;
use crate::util::now;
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

/// Take the lock in one step, unless another run holds it; a stale one is taken over. The
/// lock is written whole under a name of its own, then linked into place: no one ever reads it
/// half written.
pub fn lock(root: &Path) -> Option<Lock> {
    let path = base(root).join("lock");
    let _ = std::fs::create_dir_all(base(root));
    if path.exists() && stale(&path) {
        // Taken over by renaming: of two runs that saw it stale, only one rename succeeds.
        let aside = base(root).join(format!("lock.stale.{}", std::process::id()));
        if std::fs::rename(&path, &aside).is_err() {
            return None;
        }
        let _ = std::fs::remove_file(aside);
    }
    let mine = base(root).join(format!("lock.{}", std::process::id()));
    std::fs::write(&mine, now().to_string()).ok()?;
    let taken = std::fs::hard_link(&mine, &path).is_ok();
    let _ = std::fs::remove_file(&mine);
    taken.then(|| Lock(path))
}

#[cfg(test)]
#[path = "lock_test.rs"]
mod tests;
