//! Compare completed Git checks over a single half-open window.
mod query;
mod render;
use super::{Result, data_path, open_reader};
use serde::Serialize;
use std::collections::BTreeMap;

const PHASES: [&str; 4] = ["pre-commit", "commit-msg", "pre-push", "other"];

#[derive(Default, Serialize)]
struct Outcomes {
    ok: i64,
    fail: i64,
    unknown: i64,
}

#[derive(Serialize)]
struct Totals {
    alias: String,
    git_events: i64,
    git_by_event: BTreeMap<&'static str, Outcomes>,
}

impl Totals {
    fn empty(alias: &str) -> Self {
        Self {
            alias: alias.to_owned(),
            git_events: 0,
            git_by_event: PHASES.map(|name| (name, Outcomes::default())).into(),
        }
    }
}

#[derive(Serialize)]
pub struct GitPhases {
    schema_version: u8,
    since: i64,
    until: i64,
    days: u32,
    checkouts: Vec<Totals>,
}

/// Supply the same verified roots and public labels as checkout_stats.
pub fn git_phases(days: u32, end: Option<i64>, roots: &[(String, String)]) -> Result<GitPhases> {
    let until = end.unwrap_or_else(|| crate::util::now().floor() as i64);
    let since = until
        .checked_sub(i64::from(days) * 86400)
        .ok_or(rusqlite::Error::InvalidParameterName("until".into()))?;
    let mut checkouts: Vec<_> = roots
        .iter()
        .map(|(alias, _)| Totals::empty(alias))
        .collect();
    let db = open_reader(&data_path())?;
    query::count(&db, roots, since, until, &mut checkouts)?;
    Ok(GitPhases {
        schema_version: 1,
        since,
        until,
        days,
        checkouts,
    })
}
