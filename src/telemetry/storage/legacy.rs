use super::permissions::{require, safe_file};
use rusqlite::{Connection, OpenFlags};
use std::fs::{Metadata, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

// A matching filename alone does not establish that this is an Ariki database.
fn legacy(path: &Path) -> rusqlite::Result<bool> {
    let db = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    db.busy_timeout(std::time::Duration::ZERO)?;
    let mut tables = db.prepare("SELECT sql FROM sqlite_schema WHERE type='table' AND name IN ('events','sessions') ORDER BY name")?;
    let actual = tables
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let schema = super::super::SCHEMA.replace(" IF NOT EXISTS", "");
    let expected = schema
        .split(';')
        .map(str::trim)
        .filter(|sql| sql.starts_with("CREATE TABLE"));
    Ok(actual.iter().map(String::as_str).eq(expected))
}

pub(super) fn tighten(path: &Path, meta: &Metadata) -> io::Result<()> {
    safe_file(meta)?;
    require(matches!(meta.mode() & 0o7777, 0o644 | 0o640 | 0o604))?;
    require(matches!(legacy(path), Ok(true)))?;
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    let actual = file.metadata()?;
    safe_file(&actual)?;
    require((actual.dev(), actual.ino()) == (meta.dev(), meta.ino()))?;
    require(matches!(
        actual.mode() & 0o7777,
        0o644 | 0o640 | 0o604 | 0o600
    ))?;
    file.set_permissions(Permissions::from_mode(0o600))
}
