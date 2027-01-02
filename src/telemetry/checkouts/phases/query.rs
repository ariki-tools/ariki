//! Only slot numbers and fixed categories cross the SQL boundary.
use super::{PHASES, Totals};
use rusqlite::{Connection, Result, ToSql};

pub(super) fn count(
    db: &Connection,
    roots: &[(String, String)],
    since: i64,
    until: i64,
    totals: &mut [Totals],
) -> Result<()> {
    let slots = (0..roots.len())
        .map(|i| format!("(?,{i})"))
        .collect::<Vec<_>>()
        .join(",");
    let mut args: Vec<&dyn ToSql> = roots.iter().map(|(_, path)| path as &dyn ToSql).collect();
    args.extend([&since as &dyn ToSql, &until]);
    let sql = format!(
        "WITH selected(path,slot) AS (VALUES {slots})
         SELECT selected.slot,
                CASE e.event COLLATE BINARY
                    WHEN 'pre-commit' THEN 0 WHEN 'commit-msg' THEN 1
                    WHEN 'pre-push' THEN 2 ELSE 3 END,
                COUNT(*),
                COUNT(*) FILTER (WHERE e.decision COLLATE BINARY = 'ok'),
                COUNT(*) FILTER (WHERE e.decision COLLATE BINARY = 'fail')
         FROM events AS e JOIN selected ON e.repo COLLATE BINARY = selected.path
         WHERE e.ts >= ? AND e.ts < ? AND e.agent COLLATE BINARY = 'git'
         GROUP BY 1,2"
    );
    let mut statement = db.prepare(&sql)?;
    let mut rows = statement.query(args.as_slice())?;
    while let Some(row) = rows.next()? {
        let entry = &mut totals[row.get::<_, u32>(0)? as usize];
        let phase = PHASES[row.get::<_, u32>(1)? as usize];
        let total: i64 = row.get(2)?;
        let counts = entry.git_by_event.entry(phase).or_default();
        counts.ok = row.get(3)?;
        counts.fail = row.get(4)?;
        counts.unknown = total - counts.ok - counts.fail;
        entry.git_events += total;
    }
    Ok(())
}
