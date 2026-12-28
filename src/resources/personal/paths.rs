//! Check every ancestor before creating state or reading a policy.
use super::{INVALID, Result, UNSAFE, storage};
use std::fs;
use std::io::ErrorKind;

use std::path::{Component, Path};

pub(super) fn outside_git(path: &Path) -> bool {
    absent(&path.join(".git")) == Ok(true)
}

pub(super) fn trusted(path: &Path, checkout: &fs::Metadata) -> Result<()> {
    (storage::trusted_directory(path, checkout) && outside_git(path))
        .then_some(())
        .ok_or(UNSAFE)
}

fn absolute(home: &Path) -> Result<()> {
    let normal = home
        .components()
        .all(|part| matches!(part, Component::RootDir | Component::Normal(_)));
    (normal && home.is_absolute() && home.parent().is_some())
        .then_some(())
        .ok_or(UNSAFE)
}

pub(super) fn validate(home: &Path, cwd: &Path) -> Result<fs::Metadata> {
    absolute(home)?;
    let checkout = fs::metadata(cwd).map_err(|_| UNSAFE)?;
    for path in home.ancestors().collect::<Vec<_>>().into_iter().rev() {
        trusted(path, &checkout)?;
    }
    super::account::require_owner(home)?;
    Ok(checkout)
}

pub(super) fn absent(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(true),
        Err(_) => Err(INVALID),
    }
}
