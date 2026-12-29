//! Publish a complete private directory without replacing an existing pool.
//! A crash before publication can leave only an unused staging directory.
use super::{Result, STATE, Store};
use std::ffi::CString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

pub(super) fn ensure(home: &Path, root: &Path, cwd: &Path) -> Result<()> {
    if !super::absent(root)? {
        return Ok(());
    }
    let staging = tempfile::Builder::new()
        .prefix(".ariki-init-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir_in(home)
        .map_err(|_| STATE)?;
    Store::new(staging.path(), cwd)
        .and_then(|s| s.initialize())
        .map_err(|_| STATE)?;
    if publish(staging.path(), root)? {
        // The old name no longer belongs to us.
        let _ = staging.keep();
        fs::File::open(home)
            .and_then(|d| d.sync_all())
            .map_err(|_| STATE)?;
    }
    Ok(())
}

fn publish(from: &Path, to: &Path) -> Result<bool> {
    let name = |p: &Path| CString::new(p.as_os_str().as_bytes()).map_err(|_| STATE);
    let (from, to) = (name(from)?, name(to)?);
    // SAFETY: both names are NUL-terminated and valid throughout the rename.
    #[cfg(target_os = "macos")]
    let rc = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    #[cfg(target_os = "linux")]
    let rc = unsafe {
        libc::renameat2(
            libc::AT_FDCWD,
            from.as_ptr(),
            libc::AT_FDCWD,
            to.as_ptr(),
            libc::RENAME_NOREPLACE,
        )
    };
    if rc == 0 {
        return Ok(true);
    }
    match std::io::Error::last_os_error().raw_os_error() {
        Some(libc::EEXIST | libc::ENOTEMPTY) => Ok(false),
        _ => Err(STATE),
    }
}
