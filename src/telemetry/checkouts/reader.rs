//! Stream selected events in a single query. Never read session totals.
use super::Checkout;
use crate::telemetry::now;
use rusqlite::{Connection, Result, Row, Statement, ToSql};
use std::collections::HashMap;

pub(super) fn read_events(
    db: &Connection,
    roots: &[(String, String)],
    checkouts: &mut [Checkout],
    days: u32,
) -> Result<()> {
    let positions: HashMap<_, _> = roots
        .iter()
        .enumerate()
        .map(|(i, (_, path))| (path.as_str(), i))
        .collect();
    let since = now() - f64::from(days) * 86400.0;
    let mut statement = selected_query(db, positions.len())?;
    let mut args: Vec<&dyn ToSql> = vec![&since];
    for path in positions.keys() {
        args.push(path);
    }
    let mut rows = statement.query(args.as_slice())?;
    while let Some(row) = rows.next()? {
        let path = row.get_ref(0)?.as_str()?;
        let index = positions.get(path).ok_or(rusqlite::Error::InvalidQuery)?;
        record(&mut checkouts[*index], row)?;
    }
    Ok(())
}

fn selected_query(db: &Connection, count: usize) -> Result<Statement<'_>> {
    let slots = vec!["?"; count].join(",");
    db.prepare(&format!(
        "SELECT repo, IFNULL(agent,''), IFNULL(decision,''), duration_ms FROM events
         WHERE ts >= ? AND repo COLLATE BINARY IN ({slots})"
    ))
}

fn record(checkout: &mut Checkout, row: &Row<'_>) -> Result<()> {
    let agent = row.get_ref(1)?.as_str()?;
    let decision = row.get_ref(2)?.as_str()?;
    let elapsed = row.get_ref(3)?.as_i64().unwrap_or_default();
    checkout.record(agent, decision, elapsed);
    Ok(())
}
