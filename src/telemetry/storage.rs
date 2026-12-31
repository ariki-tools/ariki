//! Keep SQLite paths private without changing the process-wide umask.
use rusqlite::{Connection, OpenFlags};
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

mod directory;
mod initialize;
mod legacy;
mod permissions;
use permissions::private_file;

const DATABASE: &str = "ariki.db";

fn sidecars(dir: &Path) -> io::Result<()> {
    for name in ["ariki.db-journal", "ariki.db-wal", "ariki.db-shm"] {
        check_companion(&dir.join(name))?;
    }
    Ok(())
}

fn check_companion(path: &Path) -> io::Result<()> {
    match path.symlink_metadata() {
        Ok(meta) => private_file(&meta),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

fn prepare(root: &Path, write: bool) -> io::Result<PathBuf> {
    let dir = directory::validate_root(root, write)?;
    sidecars(&dir)?;
    let path = dir.join(DATABASE);
    let meta = initialize::metadata(&path, write)?;
    if write && meta.mode() & 0o7777 != 0o600 {
        legacy::tighten(&path, &meta)?;
        sidecars(&dir)?;
    }
    private_file(&path.symlink_metadata()?)?;
    Ok(path)
}

pub(super) fn open(root: &Path, write: bool) -> rusqlite::Result<Connection> {
    let path = prepare(root, write)
        .map_err(|_| rusqlite::Error::InvalidPath(PathBuf::from("private telemetry storage")))?;
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    // SQLite must not recreate a file that vanished after verification.
    Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)
}

#[cfg(test)]
#[path = "storage_test.rs"]
mod tests;
