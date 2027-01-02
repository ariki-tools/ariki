//! Linux tells the current directory of every process in `/proc`.

use super::Process;
use std::fs::{self, DirEntry};

/// None for what is not a process, and for those of other users.
fn process(entry: DirEntry) -> Option<Process> {
    let dir = entry.path();
    Some(Process {
        pid: entry.file_name().to_str()?.parse().ok()?,
        name: fs::read_to_string(dir.join("comm")).ok()?.trim().into(),
        cwd: fs::read_link(dir.join("cwd")).ok()?,
    })
}

pub(super) fn running() -> Vec<Process> {
    let entries = fs::read_dir("/proc").into_iter().flatten().flatten();
    entries.filter_map(process).collect()
}
