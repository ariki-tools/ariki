//! Resolve candidate paths before fork. The child only calls execv.
use std::ffi::{CString, OsStr};
use std::os::unix::ffi::OsStrExt;

pub(super) fn c_string(value: &OsStr) -> Option<CString> {
    CString::new(value.as_bytes()).ok()
}

pub(super) fn search(name: &OsStr) -> Option<Vec<CString>> {
    if name.as_bytes().contains(&b'/') {
        return Some(vec![c_string(name)?]);
    }
    let path = std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into());
    std::env::split_paths(&path)
        .map(|dir| c_string(dir.join(name).as_os_str()))
        .collect()
}
