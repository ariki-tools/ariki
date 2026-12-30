//! A malformed input must never lead to a backup or an install.
use super::{Path, fs};
use std::io::ErrorKind::{NotADirectory, NotFound};

fn regular(path: &Path) -> Result<bool, ()> {
    match path.symlink_metadata() {
        Ok(meta) => meta.is_file().then_some(true).ok_or(()),
        Err(e) if matches!(e.kind(), NotFound | NotADirectory) => Ok(false),
        _ => Err(()),
    }
}

pub(in crate::setup::targets::scope) fn text(path: &Path) -> Result<String, ()> {
    use std::io::Read;
    if !regular(path)? {
        return Ok(String::new());
    }
    const LIMIT: u64 = 1024 * 1024;
    let file = fs::File::open(path).map_err(|_| ())?;
    let mut data = String::new();
    file.take(LIMIT + 1)
        .read_to_string(&mut data)
        .map_err(|_| ())?;
    (data.len() <= LIMIT as usize).then_some(data).ok_or(())
}

pub(super) fn any(base: &Path, names: &[&str]) -> Result<bool, ()> {
    let mut found = false;
    for name in names {
        found |= regular(&base.join(name))?;
    }
    Ok(found)
}
