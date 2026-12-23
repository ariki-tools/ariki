//! Git's text helper trims whitespace. Hook paths and NUL records need exact bytes.
use crate::util::{command, wait};

use std::{
    io::{self, Read},
    path::Path,
    process::Stdio,
    thread,
    time::Duration,
};

const MAX: u64 = 4 * 1024 * 1024;

fn read_bytes(stdout: impl Read) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    stdout.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err(failed());
    }
    Ok(bytes)
}

fn query(root: &Path, args: &[&str]) -> io::Result<(i32, Vec<u8>)> {
    let mut child = command(&["git"], Some(root), false)
        .args(args)
        .stderr(Stdio::null())
        .spawn()?;
    let stdout = child.stdout.take().ok_or_else(failed)?;
    let output = thread::spawn(move || read_bytes(stdout));
    let status = wait(&mut child, Duration::from_secs(10)).ok_or_else(failed)?;
    let bytes = output.join().map_err(|_| failed())??;
    Ok((status, bytes))
}

pub(super) fn failed() -> io::Error {
    io::Error::other("Cannot safely inspect Git hook configuration")
}

pub(super) fn read(root: &Path, args: &[&str]) -> io::Result<Option<Vec<u8>>> {
    let (status, data) = query(root, args)?;
    match status {
        0 => Ok(Some(data)),
        1 if data.is_empty() => Ok(None),
        _ => Err(failed()),
    }
}
