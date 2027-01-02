//! Run a tool whose output may not be text, such as file names.
use super::{command, wait};
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

/// Its stdout as it came. None unless it ends well, in time and read whole.
pub(crate) fn run_bytes(cmd: &[&str], cwd: &Path, secs: u64) -> Option<Vec<u8>> {
    let mut command = command(cmd, Some(cwd), false);
    let mut child = command.stderr(Stdio::null()).spawn().ok()?;
    let mut stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let ended_well = wait(&mut child, Duration::from_secs(secs)) == Some(0);
    ended_well.then(|| reader.join().ok()?.ok())?
}
