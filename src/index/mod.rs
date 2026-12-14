//! Precise indexes, built ahead of time: the SCIP indexers the project chose run in the
//! background after a commit and when a session starts, never inside a gate, and their
//! indexes are kept by the state of the code they read. kimün reads them where they match;
//! everything else falls back to what syntax tells. Automatic runs start only in a clone where
//! the person ran `ariki index` once: a repository cannot start its own toolchain alone.

mod exec;
mod indexers;
mod lock;
mod prune;
mod run;
mod state;
mod store;
mod trust;

pub use indexers::{INDEXERS, chosen};
pub use state::state;
pub use store::status;
pub use trust::trusted;

use crate::config::Config;
use crate::util::spawn_background;
use serde_json::Value;
use std::path::Path;

/// Run every chosen indexer over its project roots, unless another run is going on (None).
/// A run by hand trusts the clone for automatic runs.
pub fn index(root: &Path, cfg: &Config, by_hand: bool) -> Option<Vec<Value>> {
    let indexers = chosen(root, cfg);
    if indexers.is_empty() || !(by_hand || trusted(root)) {
        return Some(vec![]);
    }
    if by_hand {
        trust::trust(root);
    }
    let _lock = lock::lock(root)?;
    let Some(state) = state(root) else {
        return Some(vec![]);
    };
    let roots = indexers
        .iter()
        .flat_map(|i| i.roots(root).into_iter().map(move |d| (i, d)));
    let results: Vec<Value> = roots.map(|(i, d)| run::one(root, &state, i, &d)).collect();
    store::touch(root, &state);
    store::record(root, &state, &results);
    prune::prune(root, &state);
    Some(results)
}

/// Start an index run in the background, when the project chose an indexer and the person
/// trusted this clone with a run by hand.
pub fn in_background(root: &Path, cfg: &Config) {
    if trusted(root) && !chosen(root, cfg).is_empty() {
        spawn_background(&["index", "--auto"], root);
    }
}
