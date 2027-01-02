//! Collect a complete byte listing without retaining diagnostics.
use super::{command, wait};
use std::io::{Read, Result, copy, sink};
use std::path::Path;
use std::thread::spawn;
use std::time::Duration;

fn read_listing(mut stream: impl Read) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Git can warn about an unreadable directory and still exit successfully.
/// Even a well-formed list of paths could then omit the only copy of a file.
pub(crate) fn run_bytes(cmd: &[&str], cwd: &Path, secs: u64) -> Option<Vec<u8>> {
    let mut process = command(cmd, Some(cwd), false);
    let mut child = process.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let mut stderr = child.stderr.take()?;
    let diagnostics = spawn(move || copy(&mut stderr, &mut sink()));
    let reader = spawn(move || read_listing(stdout));
    let timeout = Duration::from_secs(secs);
    if wait(&mut child, timeout)? != 0 {
        return None;
    }
    match diagnostics.join() {
        Ok(Ok(0)) => reader.join().ok()?.ok(),
        _ => None,
    }
}
