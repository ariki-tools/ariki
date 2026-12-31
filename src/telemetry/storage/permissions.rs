//! POSIX access rules for the database, SQLite companions and parent directories.
use std::{
    fs::Metadata,
    io::{self, ErrorKind},
    os::unix::fs::MetadataExt,
};

pub(super) fn require(condition: bool) -> io::Result<()> {
    condition
        .then_some(())
        .ok_or(ErrorKind::PermissionDenied.into())
}

fn owner() -> u32 {
    // SAFETY: geteuid has no preconditions.
    unsafe { libc::geteuid() }
}

pub(super) fn safe_file(meta: &Metadata) -> io::Result<()> {
    require(meta.is_file() && meta.nlink() == 1 && meta.uid() == owner())
}

pub(super) fn private_file(meta: &Metadata) -> io::Result<()> {
    safe_file(meta)?;
    require(meta.mode() & 0o7777 == 0o600)
}

pub(super) fn check_directory(meta: &Metadata, leaf: bool) -> io::Result<()> {
    require(meta.is_dir())?;
    let system = !leaf && meta.uid() == 0;
    require(system || meta.uid() == owner())?;
    require(meta.mode() & 0o022 == 0 || (system && meta.mode() & 0o1000 != 0))
}
