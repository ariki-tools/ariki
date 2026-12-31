//! Create the database with private permissions before SQLite can write the header.
use std::fs::{Metadata, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

pub(super) fn metadata(path: &Path, create: bool) -> io::Result<Metadata> {
    match path.symlink_metadata() {
        Err(e) if create && e.kind() == ErrorKind::NotFound => create_private(path),
        result => result,
    }
}

fn create_private(path: &Path) -> io::Result<Metadata> {
    // Only one first writer can win. Validate the winner before SQLite opens it.
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path);
    match file {
        Ok(file) => file.metadata(),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => path.symlink_metadata(),
        Err(e) => Err(e),
    }
}
