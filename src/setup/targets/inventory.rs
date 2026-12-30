//! Git returns raw paths with -z. Reject undecodable or truncated inventories.
use super::{BTreeSet, Path};
use crate::util::{command, wait};
use std::{io::Read, process::Stdio, thread, time::Duration};

const LIMIT: u64 = 64 * 1024 * 1024;

fn records(stream: impl Read) -> Result<BTreeSet<String>, ()> {
    let mut bytes = Vec::new();
    stream
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| ())?;
    if bytes.len() as u64 > LIMIT {
        return Err(());
    }
    let text = String::from_utf8(bytes).map_err(|_| ())?;
    if !text.is_empty() && !text.ends_with('\0') {
        return Err(());
    }
    Ok(text.split_terminator('\0').map(String::from).collect())
}

pub(super) fn files(root: &Path) -> Result<BTreeSet<String>, ()> {
    let mut child = command(
        &[
            "git",
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
        Some(root),
        false,
    )
    .stderr(Stdio::null())
    .spawn()
    .map_err(|_| ())?;
    let stream = child.stdout.take().ok_or(())?;
    let output = thread::spawn(move || records(stream));
    let status = wait(&mut child, Duration::from_secs(60));
    if status != Some(0) {
        return Err(());
    }
    output.join().map_err(|_| ())?
}
