//! Bound reads even if the file grows or changes between inspection and open.
use std::fs::{File, Metadata, OpenOptions};
use std::io::{self, Read};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

const LIMIT: u64 = 256 * 1024;

fn validate(meta: &Metadata) -> io::Result<()> {
    if !meta.is_file() || meta.nlink() != 1 {
        return Err(io::Error::other("linked or special hook"));
    }
    if meta.len() > LIMIT {
        return Err(io::Error::other("oversized hook"));
    }
    Ok(())
}

pub(super) fn open(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    validate(&file.metadata()?)?;
    Ok(file)
}

pub(super) fn script(path: &Path) -> io::Result<Option<String>> {
    let meta = path.symlink_metadata()?;
    validate(&meta)?;
    if meta.mode() & 0o111 == 0 {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    open(path)?.take(LIMIT + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > LIMIT {
        return Err(io::Error::other("hook exceeds read limit"));
    }
    Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
}
