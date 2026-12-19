//! Completed dispatches only. An intentional denial or a failed code check is a working hook.
use crate::util::{data_path, now};
use rusqlite::{Connection, OpenFlags};
use std::{collections::HashMap, path::Path};

#[derive(Debug)]
pub(crate) struct Activity {
    pub calls: i64,
    pub errors: i64,
    pub age: u64,
    pub longest: i64,
}
pub(crate) type History = HashMap<(String, String), Activity>;

fn query(db: &Connection, root: &Path) -> rusqlite::Result<History> {
    let mut stmt = db.prepare(
        "SELECT agent,event,count(*),
        sum(CASE WHEN detail='invalid-hook-input' THEN 1 ELSE 0 END),
        max(ts),max(duration_ms) FROM events WHERE repo=?1 AND ts>=?2
        GROUP BY agent,event",
    )?;
    let end = now();
    stmt.query_map((root.to_string_lossy().as_ref(), end - 604800.), |row| {
        let last: f64 = row.get(4)?;
        Ok((
            (row.get(0)?, row.get(1)?),
            Activity {
                calls: row.get(2)?,
                errors: row.get(3)?,
                age: (end - last) as u64,
                longest: row.get(5)?,
            },
        ))
    })?
    .collect()
}

pub(crate) fn recent(root: &Path) -> rusqlite::Result<History> {
    let path = data_path().join("ariki.db");
    if matches!(path.try_exists(), Ok(false)) {
        return Ok(History::new());
    }
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(std::time::Duration::from_millis(50))?;
    query(&db, root)
}

/// Bound the status line query to the last hour. Never wait for a busy writer.
pub(crate) fn repeated_invalid_input(root: &Path) -> bool {
    if !crate::config::load(Some(root)).is_ok_and(|cfg| cfg.telemetry.enabled) {
        return false;
    }
    let path = data_path().join("ariki.db");
    let Ok(db) = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY) else {
        return false;
    };
    let _ = db.busy_timeout(std::time::Duration::ZERO);
    db.query_row("SELECT 1 FROM events WHERE ts>=?1 AND repo=?2 AND detail='invalid-hook-input' LIMIT 1 OFFSET 1",
        (now()-3600.,root.to_string_lossy().as_ref()),|_|Ok(())).is_ok()
}
