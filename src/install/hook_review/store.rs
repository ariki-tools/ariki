//! One private file per checkout. No command text, URLs or project paths on disk.
use super::{git, read};
use sha2::{Digest, Sha256};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

fn unsafe_store() -> io::Error {
    io::Error::other(
        "Use a private home directory outside the repository for Git command approvals",
    )
}

fn directory(root: &Path) -> io::Result<PathBuf> {
    let home = crate::util::home();
    if !home.is_absolute() {
        return Err(unsafe_store());
    }
    let dir = home.canonicalize()?.join(".ariki-command-approvals");
    if dir.starts_with(root.canonicalize()?) || !git::unlinked(&dir) {
        return Err(unsafe_store());
    }
    Ok(dir)
}

fn private(dir: &Path) -> io::Result<()> {
    let meta = dir.symlink_metadata()?;
    // SAFETY: geteuid has no preconditions.
    let owner = unsafe { libc::geteuid() };
    if !meta.is_dir() || meta.uid() != owner || meta.mode() & 0o077 != 0 {
        return Err(unsafe_store());
    }
    Ok(())
}

pub(super) fn key(root: &Path) -> io::Result<String> {
    let path = root.canonicalize()?;
    let git = git::default_dir(root)?;
    let meta = git.parent().ok_or_else(unsafe_store)?.metadata()?;
    let mut hash = Sha256::new();
    hash.update(path.as_os_str().as_encoded_bytes());
    hash.update([0]);
    hash.update(git.as_os_str().as_encoded_bytes());
    hash.update(meta.dev().to_be_bytes());
    hash.update(meta.ino().to_be_bytes());
    Ok(format!("{:x}", hash.finalize()))
}

pub(super) fn approved(root: &Path, id: &str) -> io::Result<bool> {
    let dir = directory(root)?;
    private(&dir)?;
    let mut bytes = Vec::new();
    read::open(&dir.join(key(root)?))?
        .take(65)
        .read_to_end(&mut bytes)?;
    Ok(bytes == id.as_bytes())
}

pub(super) fn save(root: &Path, id: &str) -> io::Result<()> {
    let dir = directory(root)?;
    if !dir.try_exists()? {
        fs::DirBuilder::new().mode(0o700).create(&dir)?;
    }
    private(&dir)?;
    let mut file = tempfile::NamedTempFile::new_in(&dir)?;
    file.write_all(id.as_bytes())?;
    file.persist(dir.join(key(root)?))?;
    Ok(())
}

pub(super) fn forget(root: &Path) -> io::Result<()> {
    match remove(root) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn remove(root: &Path) -> io::Result<()> {
    let dir = directory(root)?;
    private(&dir)?;
    fs::remove_file(dir.join(key(root)?))
}
