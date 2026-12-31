use super::permissions::{check_directory, require};
use std::fs::DirBuilder;
use std::io::{self, ErrorKind};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Component, Path, PathBuf};

pub(super) fn validate_root(root: &Path, create: bool) -> io::Result<PathBuf> {
    require(root.is_absolute() && root.parent().is_some())?;
    require(!root.components().any(|c| c == Component::ParentDir))?;
    let mut dir = PathBuf::new();
    let mut parts = root.components().peekable();
    while let Some(part) = parts.next() {
        dir.push(part);
        #[cfg(target_os = "macos")]
        resolve_system_alias(&mut dir)?;
        validate(&dir, create, parts.peek().is_none())?;
    }
    Ok(dir)
}

fn create_directory(path: &Path) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(path) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        result => result,
    }
}

fn validate(dir: &Path, create: bool, leaf: bool) -> io::Result<()> {
    if create && !dir.try_exists()? {
        create_directory(dir)?;
    }
    check_directory(&dir.symlink_metadata()?, leaf)?;
    // A database in a source tree can be committed by mistake.
    require(!dir.join(".git").try_exists()?)
}

// macOS exposes temporary directories through these system aliases.
#[cfg(target_os = "macos")]
fn resolve_system_alias(dir: &mut PathBuf) -> io::Result<()> {
    if matches!(dir.to_str(), Some("/var" | "/tmp")) {
        *dir = dir.canonicalize()?;
    }
    Ok(())
}
