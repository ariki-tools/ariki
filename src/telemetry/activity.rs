//! Completed dispatches only. An intentional denial or a failed code check is a working hook.
use crate::util::{data_path, now};
use rusqlite::{Connection, OpenFlags};
use std::{collections::HashMap, path::Path};

#[derive(Debug)]
pub(crate) struct Activity {
    pub calls: i64,
    pub errors: i64,
    pub blocked: i64,
    pub findings: i64,
    pub age: u64,
    pub longest: i64,
}
pub(crate) type History = HashMap<(String, String), Activity>;

fn query(db: &Connection, root: &Path) -> rusqlite::Result<History> {
    let mut stmt = db.prepare(
        "SELECT agent,event,count(*),
        sum(CASE WHEN detail='invalid-hook-input' THEN 1 ELSE 0 END),
        max(ts),coalesce(max(duration_ms),0),
        count(CASE WHEN decision IN ('deny','block') THEN 1 END),
        count(CASE WHEN decision='fail' AND rule='edit.check' THEN 1 END) FROM events WHERE repo=?1 AND ts>=?2 AND agent IS NOT NULL AND event IS NOT NULL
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
                blocked: row.get(6)?,
                findings: row.get(7)?,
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

/// A malformed request is rare. Check for recurrence only then, outside the render path.
fn note_invalid(root: &Path) {
    let Ok(db) = Connection::open_with_flags(
        data_path().join("ariki.db"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    ) else {
        return;
    };
    let _ = db.busy_timeout(std::time::Duration::ZERO);
    let repeated=db.query_row("SELECT 1 FROM events WHERE ts>=?1 AND repo=?2 AND detail='invalid-hook-input' LIMIT 1 OFFSET 1",
        (now()-3600.,root.to_string_lossy().as_ref()),|_|Ok(())).is_ok();
    if repeated {
        let _ = std::fs::write(crate::util::state_dir(root).join("invalid-input.last"), "");
    }
}

pub(crate) fn record_hook(event: &super::Record<'_>, enabled: bool) {
    super::record(event, enabled);
    if enabled && event.detail == "invalid-hook-input" && !event.repo.is_empty() {
        note_invalid(Path::new(event.repo))
    }
}
pub(crate) fn recent_warning(state: &Path, root: &Path) -> bool {
    let recent = std::fs::metadata(state.join("invalid-input.last"))
        .and_then(|m| m.modified())
        .is_ok_and(|m| m.elapsed().is_ok_and(|age| age.as_secs() < 3600));
    recent && crate::config::load(Some(root)).is_ok_and(|cfg| cfg.telemetry.enabled)
}
