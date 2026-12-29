//! Evidence for a dedicated process group. A reused or inaccessible group
//! may delay cleanup. It must never authorize a release or a signal.

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Leader {
    pub pid: i32,
    pub started: i64,
}

#[derive(Debug, PartialEq)]
pub(super) enum Group {
    Present,
    Empty,
    Unknown,
}

impl Leader {
    pub fn inspect(id: u32) -> Option<Self> {
        let pid = i32::try_from(id).ok().filter(|p| *p > 1)?;
        let (group, started) = identity(pid)?;
        (pid == group && started > 0).then_some(Self { pid, started })
    }

    pub fn group(self) -> Group {
        if self.pid <= 1 {
            return Group::Unknown;
        }
        // SAFETY: signal zero checks existence only. Exclude special targets
        // 0 and -1, and never use a reused numeric group for delivery.
        if unsafe { libc::kill(-self.pid, 0) } == 0 {
            return Group::Present;
        }
        group_error(std::io::Error::last_os_error().raw_os_error())
    }
}

fn group_error(errno: Option<i32>) -> Group {
    match errno {
        Some(libc::ESRCH) => Group::Empty,
        _ => Group::Unknown,
    }
}

#[cfg(target_os = "linux")]
pub(super) fn identity(pid: i32) -> Option<(i32, i64)> {
    let stat = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    linux_identity(pid, &stat)
}

#[cfg(any(target_os = "linux", test))]
fn linux_identity(pid: i32, stat: &[u8]) -> Option<(i32, i64)> {
    // The executable name can contain parentheses, newlines and non-UTF8 bytes.
    let data = stat.strip_prefix(format!("{pid} (").as_bytes())?;
    let close = data.iter().rposition(|byte| *byte == b')')?;
    let fields = std::str::from_utf8(&data[close..])
        .ok()?
        .strip_prefix(") ")?;
    let mut parts = fields.split_ascii_whitespace();
    // Fields 5 (pgrp) and 22 (starttime), starting at field 3.
    let group = parts.nth(2)?.parse().ok()?;
    let start = parts.nth(16)?.parse().ok()?;
    Some((group, start))
}

#[cfg(target_os = "macos")]
pub(super) use super::native::process_identity as identity;

#[cfg(test)]
#[path = "process_test.rs"]
mod tests;
