//! Resolve the OS account once, before admission can hold the writer lock.
use super::{Result, UNSAFE};
use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::OnceLock;

fn account_home() -> Result<PathBuf> {
    let mut buf = vec![0u8; 65536];
    let mut entry = std::mem::MaybeUninit::<libc::passwd>::uninit();
    let mut found = std::ptr::null_mut();
    // SAFETY: the result and scratch buffer live through the copy of pw_dir.
    unsafe {
        let rc = libc::getpwuid_r(
            libc::geteuid(),
            entry.as_mut_ptr(),
            buf.as_mut_ptr().cast(),
            buf.len(),
            &mut found,
        );
        if rc != 0 || found.is_null() || (*found).pw_dir.is_null() {
            return Err(UNSAFE);
        }
        Ok(OsStr::from_bytes(CStr::from_ptr((*found).pw_dir).to_bytes()).into())
    }
}

pub(super) fn home() -> Result<PathBuf> {
    static ACCOUNT: OnceLock<Result<PathBuf>> = OnceLock::new();
    let path = ACCOUNT.get_or_init(account_home).clone()?;
    if std::env::var_os("HOME").as_deref() != Some(path.as_os_str()) {
        return Err(UNSAFE);
    }
    Ok(path)
}

pub(super) fn require_owner(home: &std::path::Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let owner = std::fs::metadata(home).map_err(|_| UNSAFE)?.uid();
    // SAFETY: geteuid has no preconditions.
    (owner == unsafe { libc::geteuid() })
        .then_some(())
        .ok_or(UNSAFE)
}
