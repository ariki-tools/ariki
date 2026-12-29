//! Only freshly initialized stores receive an application identifier.
//! Reopening a queue must never repair or adopt an unrelated schema.

use super::{Error, Result};
use rusqlite::{Connection, OpenFlags, config::DbConfig};
use std::path::Path;

const APPLICATION: i32 = i32::from_be_bytes(*b"ARQ1");

pub(super) fn connect(path: &Path) -> Result<Connection> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    let db = Connection::open_with_flags(path, flags)?;
    harden(&db)?;
    Ok(db)
}

fn harden(db: &Connection) -> rusqlite::Result<()> {
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
    db.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    #[cfg(target_os = "macos")]
    db.pragma_update(None, "fullfsync", true)?;
    if db.is_readonly(rusqlite::MAIN_DB)? {
        return Err(rusqlite::Error::InvalidQuery);
    }
    Ok(())
}

pub(super) fn mark(db: &Connection) -> Result<()> {
    db.pragma_update(None, "application_id", APPLICATION)
        .map_err(Error::from)
}

pub(super) fn verify(db: &mut Connection) -> Result<()> {
    let tx = db.transaction()?;
    let valid = matches_schema(&tx)?;
    tx.commit()?;
    valid.then_some(()).ok_or(Error::Invalid)
}

fn matches_schema(db: &Connection) -> rusqlite::Result<bool> {
    let id: i32 = db.pragma_query_value(None, "application_id", |row| row.get(0))?;
    let version: i64 = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if id != APPLICATION || version != 1 {
        return Ok(false);
    }
    objects_match(db)
}

fn objects_match(db: &Connection) -> rusqlite::Result<bool> {
    let mut statement = db.prepare(OBJECTS)?;
    let objects = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let schema = super::super::SCHEMA.replace(" IF NOT EXISTS", "");
    let expected = schema.trim().split_terminator(';').map(str::trim);
    Ok(objects.iter().map(String::as_str).eq(expected))
}

const OBJECTS: &str = "
SELECT sql FROM sqlite_schema WHERE name NOT GLOB 'sqlite_*'
ORDER BY type DESC, name";
