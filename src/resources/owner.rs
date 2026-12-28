//! A missing proc record alone is not evidence of death. Only the kernel's
//! explicit no-such-process result in the original PID namespace qualifies.

use super::process::identity;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Presence {
    Live,
    Gone,
    Unknown,
}

pub(super) fn current() -> Option<(i32, i64, i64)> {
    let pid = i32::try_from(std::process::id()).ok()?;
    let (_, birth) = identity(pid).filter(|(_, start)| *start > 0)?;
    Some((pid, birth, scope()?))
}

#[cfg(target_os = "linux")]
pub(super) fn scope() -> Option<i64> {
    use std::os::unix::fs::MetadataExt;
    // A procfs mount from another namespace can address an unrelated process.
    let mounted_pid = std::fs::read_link("/proc/self").ok()?;
    if mounted_pid.to_str()?.parse::<u32>().ok()? != std::process::id() {
        return None;
    }
    let namespace = std::fs::metadata("/proc/self/ns/pid").ok()?;
    i64::try_from(namespace.ino()).ok()
}

#[cfg(target_os = "macos")]
pub(super) fn scope() -> Option<i64> {
    Some(0)
}

pub(super) fn presence(pid: i32, birth: i64) -> Presence {
    if pid <= 0 || birth <= 0 {
        return Presence::Unknown;
    }
    // SAFETY: getpgid performs a read-only lookup and sends no signal.
    if unsafe { libc::getpgid(pid) } < 0 {
        return lookup_error(std::io::Error::last_os_error().raw_os_error());
    }
    classify(birth, identity(pid))
}

fn classify(birth: i64, observed: Option<(i32, i64)>) -> Presence {
    match observed {
        Some((_, started)) if started == birth => Presence::Live,
        _ => Presence::Unknown,
    }
}

fn lookup_error(code: Option<i32>) -> Presence {
    match code {
        Some(libc::ESRCH) => Presence::Gone,
        _ => Presence::Unknown,
    }
}

#[cfg(test)]
#[path = "owner_test.rs"]
mod tests;
