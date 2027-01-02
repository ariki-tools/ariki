//! The number of every process.

use std::ffi::c_void;
use std::mem::size_of;

/// Room for processes born between the two calls.
const SPARE: usize = 256;

pub(super) fn pids() -> Vec<i32> {
    // SAFETY: a null buffer only asks how many there are.
    let count = unsafe { libc::proc_listallpids(std::ptr::null_mut(), 0) };
    let mut pids = vec![0_i32; usize::try_from(count).unwrap_or(0) + SPARE];
    let bytes = i32::try_from(pids.len() * size_of::<i32>()).unwrap_or(0);
    // SAFETY: the kernel writes at most `bytes` into a buffer of that size.
    let found = unsafe { libc::proc_listallpids(pids.as_mut_ptr().cast::<c_void>(), bytes) };
    pids.truncate(usize::try_from(found).unwrap_or(0));
    pids
}
