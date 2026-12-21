//! Keep the configured hook path distinct from its resolved target.
use super::query::{failed, read};
use std::os::unix::ffi::OsStrExt;
use std::{
    io,
    path::{Path, PathBuf},
};

pub(crate) fn config(root: &Path, pattern: &str) -> io::Result<String> {
    let args = ["config", "--null", "--get-regexp", pattern];
    let Some(data) = read(root, &args)? else {
        return Ok(String::new());
    };
    if !data.ends_with(&[0]) {
        return Err(failed());
    }
    String::from_utf8(data).map_err(|_| failed())
}

pub(super) fn hooks(root: &Path, default: &Path) -> io::Result<PathBuf> {
    // Git's absolute --git-path dereferences the final symlink. Inspect the configured
    // spelling first, including any trailing spaces, before following anything.
    let args = ["config", "--null", "--path", "--get", "core.hooksPath"];
    let Some(bytes) = read(root, &args)? else {
        return Ok(default.to_owned());
    };
    let path = root.canonicalize()?.join(os_path(&bytes, 0)?);
    // A trailing separator makes lstat follow a final directory link.
    Ok(path.components().collect())
}

fn os_path(bytes: &[u8], separator: u8) -> io::Result<&Path> {
    let raw = bytes.strip_suffix(&[separator]).ok_or_else(failed)?;
    if raw.is_empty() {
        return Err(failed());
    }
    Ok(Path::new(std::ffi::OsStr::from_bytes(raw)))
}

pub(super) fn default_dir(root: &Path) -> io::Result<PathBuf> {
    let args = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
    let data = read(root, &args)?.ok_or_else(failed)?;
    let path = os_path(&data, b'\n')?;
    if !path.is_absolute() {
        return Err(failed());
    }
    Ok(path.join("hooks"))
}

// Check each prefix before looking through it. A new hooks directory may not exist yet.
pub(crate) fn unlinked(path: &Path) -> bool {
    let mut prefix = PathBuf::new();
    path.components().all(|part| {
        prefix.push(part);
        match prefix.symlink_metadata() {
            Ok(meta) => meta.is_dir(),
            Err(e) => e.kind() == io::ErrorKind::NotFound,
        }
    })
}
