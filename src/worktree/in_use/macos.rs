//! macOS has no `/proc`: libproc tells the current directory of every process. Reading it here
//! instead of parsing `lsof` keeps any path intact, whatever the locale.

mod cwd;
mod pids;

use super::Process;

fn name(pid: i32) -> String {
    let mut buffer = [0_u8; 64];
    // SAFETY: the kernel writes at most the length given.
    let length = unsafe { libc::proc_name(pid, buffer.as_mut_ptr().cast(), 64) };
    let length = usize::try_from(length).unwrap_or(0).min(buffer.len());
    String::from_utf8_lossy(&buffer[..length]).into_owned()
}

fn process(pid: i32) -> Option<Process> {
    Some(Process {
        cwd: cwd::cwd(pid)?,
        name: name(pid),
        pid: u32::try_from(pid).ok()?,
    })
}

pub(super) fn running() -> Vec<Process> {
    pids::pids().into_iter().filter_map(process).collect()
}
