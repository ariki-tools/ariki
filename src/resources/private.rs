//! Check paths without opening existing database files behind SQLite's back.
//! Closing a separate descriptor can drop process-wide POSIX locks.

use super::{Error, Result};
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path};

use super::permissions;

pub(super) fn directory(root: &Path, checkout: &Path) -> Result<()> {
    require(root.is_absolute())?;
    require(!root.components().any(|c| c == Component::ParentDir))?;
    let project = fs::metadata(checkout).map_err(|_| Error::Unsafe)?;
    require(project.is_dir())?;
    let chain = root.ancestors().collect::<Vec<_>>();
    for path in chain.into_iter().rev() {
        let meta = fs::symlink_metadata(path).map_err(|_| Error::Unsafe)?;
        require(permissions::directory(&meta, &project, path == root))?;
    }
    Ok(())
}

pub(super) fn present(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            require(permissions::file(&meta))?;
            Ok(true)
        }
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(_) => Err(Error::Unavailable),
    }
}

pub(super) fn sidecar(path: &Path) -> Result<bool> {
    // A journal may lose its last link during metadata lookup. Check again
    // before rejecting it. Never accept a still-linked unsafe file.
    match present(path) {
        Err(Error::Unsafe) => present(path),
        other => other,
    }
}

fn require(condition: bool) -> Result<()> {
    condition.then_some(()).ok_or(Error::Unsafe)
}
