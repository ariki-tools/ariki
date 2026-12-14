//! Precise indexes, built ahead of time: the SCIP indexers the project chose run in the
//! background after a commit and when a session starts, never inside a gate, and their
//! indexes are kept by the state of the code they read. kimün reads them where they match;
//! everything else falls back to what syntax tells. Automatic runs start only the indexers the
//! person ran by hand in this clone: a repository cannot start its own toolchain alone.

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
use indexers::Indexer;
use serde_json::Value;
use std::path::Path;

/// The chosen indexers a run may start: all of them by hand, else those trusted by an earlier
/// run by hand.
fn allowed(root: &Path, cfg: &Config, by_hand: bool) -> Vec<&'static Indexer> {
    let ok = trusted(root);
    let mut all = chosen(root, cfg);
    all.retain(|i| by_hand || ok.iter().any(|t| t == i.tool));
    all
}

/// Run the indexers allowed over their project roots, unless another run is going on (None).
/// A run by hand trusts the indexers it ran for automatic runs.
pub fn index(root: &Path, cfg: &Config, by_hand: bool) -> Option<Vec<Value>> {
    let indexers = allowed(root, cfg, by_hand);
    if indexers.is_empty() {
        return Some(vec![]);
    }
    if by_hand {
        trust::trust(root, &indexers.iter().map(|i| i.tool).collect::<Vec<_>>());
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

/// Start an index run in the background, when an indexer the project chose was trusted by a
/// run by hand in this clone.
pub fn in_background(root: &Path, cfg: &Config) {
    if !allowed(root, cfg, false).is_empty() {
        spawn_background(&["index", "--auto"], root);
    }
}
