use super::ticks::Ticks;
use std::io::{BufRead, BufReader, Read};

pub(super) fn boot_id() -> Option<String> {
    let id = std::fs::read_to_string("/proc/sys/kernel/random/boot_id").ok()?;
    Some(id.strip_suffix('\n').unwrap_or(&id).to_owned())
}

pub(super) fn millis() -> Option<i64> {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the kernel writes a single timespec to this initialized buffer.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut ts) };
    if result != 0 {
        return None;
    }
    let seconds = u64::try_from(ts.tv_sec).ok()?;
    let nanos = u32::try_from(ts.tv_nsec).ok()?;
    let duration = std::time::Duration::new(seconds, nanos);
    i64::try_from(duration.as_millis()).ok()
}

pub(super) fn ticks() -> Option<Ticks> {
    let file = std::fs::File::open("/proc/stat").ok()?;
    let mut line = String::new();
    BufReader::new(file.take(512)).read_line(&mut line).ok()?;
    Ticks::linux(line.strip_suffix('\n')?)
}
