//! Verify that SQLite can read local history without creating sidecars.
use crate::telemetry::storage;
use rusqlite::{Connection, Result};
use std::{
    os::unix::fs::{FileExt, OpenOptionsExt},
    time::Duration,
};

// SQLite can create WAL and shared-memory files even for a read-only SELECT.
// Require the rollback journal format used by Ariki before querying the schema.
pub(super) fn open_reader(root: &std::path::Path) -> Result<Connection> {
    let db = storage::open(root, false)?;
    let mut versions = [0; 2];
    let header = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(root.join("ariki.db"))
        .and_then(|file| file.read_exact_at(&mut versions, 18));
    if header.is_err() || versions != [1, 1] {
        return Err(rusqlite::Error::InvalidQuery);
    }
    db.busy_timeout(Duration::from_secs(2))?;
    Ok(db)
}
