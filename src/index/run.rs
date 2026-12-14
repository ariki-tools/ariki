//! One indexer over one project root: written to a temporary file of its own and moved into
//! place only when the run succeeds and the code is still the state it was filed under, so a
//! killed run never leaves an index that looks done, nor one of code it did not read.

use super::exec::produce;
use super::indexers::Indexer;
use super::state::state;
use super::store;
use crate::util::now;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn record(indexer: &Indexer, dir: &str, ok: bool, note: &str, secs: f64) -> Value {
    json!({"tool": indexer.tool, "dir": dir, "ok": ok, "note": note, "seconds": secs})
}

/// Index one project root at `state`; the outcome as a record.
pub fn one(root: &Path, state_at: &str, indexer: &Indexer, dir: &str) -> Value {
    let out = store::file(root, state_at, indexer.tool, dir);
    if out.is_file() {
        return record(indexer, dir, true, "already indexed", 0.0);
    }
    let _ = std::fs::create_dir_all(out.parent().unwrap_or(root));
    let tmp = out.with_extension(format!("scip.{}.tmp", std::process::id()));
    let started = now();
    let unchanged = |w: PathBuf| match state(root).as_deref() == Some(state_at) {
        true => Ok(w),
        false => Err("the code changed while indexing; the next run indexes it".into()),
    };
    let made = produce(root, indexer, dir, &tmp).and_then(unchanged);
    let secs = ((now() - started) * 10.0).round() / 10.0;
    let moved = made.and_then(|w| std::fs::rename(&w, &out).map_err(|e| e.to_string()));
    let _ = std::fs::remove_file(&tmp);
    match moved {
        Ok(()) => record(indexer, dir, true, "", secs),
        Err(why) => record(indexer, dir, false, &why, secs),
    }
}

#[cfg(test)]
#[path = "run_test.rs"]
mod tests;
