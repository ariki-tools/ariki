//! The current directory of one process.

use std::ffi::{CStr, OsStr};
use std::mem::{MaybeUninit, size_of};
use std::os::unix::ffi::OsStrExt;

/// None for the processes of other users, which cannot be read.
pub(super) fn cwd(pid: i32) -> Option<std::path::PathBuf> {
    let mut info = MaybeUninit::<libc::proc_vnodepathinfo>::zeroed();
    let size = i32::try_from(size_of::<libc::proc_vnodepathinfo>()).ok()?;
    let flavor = libc::PROC_PIDVNODEPATHINFO;
    // SAFETY: the kernel writes at most `size` into a zeroed structure of that size.
    let read = unsafe { libc::proc_pidinfo(pid, flavor, 0, info.as_mut_ptr().cast(), size) };
    if read != size {
        return None;
    }
    // SAFETY: filled by the kernel, and plain bytes are valid anyway; the path ends in NUL.
    let info = unsafe { info.assume_init() };
    let path = unsafe { CStr::from_ptr(info.pvi_cdir.vip_path.as_ptr().cast()) };
    Some(OsStr::from_bytes(path.to_bytes()).into())
}
