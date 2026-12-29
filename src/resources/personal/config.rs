//! A missing policy selects defaults. An existing policy must specify every field.
use super::{INVALID, Policy, Result};
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;
const LIMIT: u64 = 16 * 1024;

pub(super) fn defaults() -> Result<Policy> {
    Policy::read(toml::toml! {max_concurrent = 2
        min_idle_percent = 35
        max_wait_seconds = 780
    })
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    resources: Resources,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Resources {
    tests: toml::Table,
}

fn checked(meta: fs::Metadata) -> Result<()> {
    // SAFETY: geteuid has no preconditions.
    if !meta.is_file()
        || meta.nlink() != 1
        || meta.mode() & 0o022 != 0
        || meta.uid() != unsafe { libc::geteuid() }
    {
        return Err(INVALID);
    }
    Ok(())
}

pub(super) fn read(path: &Path) -> Result<Policy> {
    checked(fs::symlink_metadata(path).map_err(|_| INVALID)?)?;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)
        .map_err(|_| INVALID)?;
    checked(file.metadata().map_err(|_| INVALID)?)?;
    let mut text = String::new();
    file.take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| INVALID)?;
    if text.len() > LIMIT as usize {
        return Err(INVALID);
    }
    let config: Config = toml::from_str(&text).map_err(|_| INVALID)?;
    Policy::read(config.resources.tests)
}
