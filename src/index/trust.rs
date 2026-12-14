//! Automatic runs need the person's say-so, per clone and per indexer: a run by hand records
//! the indexers it ran in `.git`, which nothing committed can set. An indexer a later branch
//! adds runs automatically only after another run by hand.

use super::store::base;
use std::path::Path;

/// The indexers the person ran by hand in this clone.
pub fn trusted(root: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(base(root).join("trusted")).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

pub fn trust(root: &Path, tools: &[&str]) {
    let mut all = trusted(root);
    all.extend(tools.iter().map(|t| t.to_string()));
    all.sort();
    all.dedup();
    let _ = std::fs::create_dir_all(base(root));
    let _ = std::fs::write(base(root).join("trusted"), all.join("\n"));
}

#[cfg(test)]
#[path = "trust_test.rs"]
mod tests;
