use super::{Row, table};
use std::fs::{File, OpenOptions};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

fn open(path: &Path) -> std::io::Result<File> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    Ok(file)
}

pub(super) fn reference<'a>(
    path: &Path,
    bytes: &'a mut Vec<u8>,
) -> Result<Vec<Row<'a>>, &'static str> {
    let file = open(path).map_err(|_| "unreadable_reference")?;
    let rows = validate(table::read(file, bytes)?)?;
    let mut ids = std::collections::BTreeSet::new();
    if rows.iter().any(|r| !ids.insert(r.code)) {
        return Err("duplicate_id");
    }
    Ok(rows)
}

fn token(value: &str) -> bool {
    static TOKEN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._:/+-]{0,127}$").unwrap()
    });
    TOKEN.is_match(value)
}

pub(super) fn validate(rows: Vec<Row<'_>>) -> Result<Vec<Row<'_>>, &'static str> {
    if rows.iter().all(|r| token(r.code) && token(r.decision)) {
        Ok(rows)
    } else {
        Err("invalid_token")
    }
}
