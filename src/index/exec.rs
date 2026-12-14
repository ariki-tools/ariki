//! Running an indexer: its command in the project root, outside git's hook environment, and
//! the file it wrote. One that writes in the project is refused when a file is already there,
//! and what it wrote there is removed when it fails.

use super::indexers::Indexer;
use crate::util::run_project;
use std::path::{Path, PathBuf};

/// An indexer gets this long per project root.
const BUDGET_SECS: u64 = 1800;

fn shell(argv: &[String]) -> String {
    let quoted = argv
        .iter()
        .map(|a| format!("'{}'", a.replace('\'', "'\\''")));
    quoted.collect::<Vec<_>>().join(" ")
}

/// Run the indexer; the file it wrote, or why it did not.
pub(super) fn produce(
    root: &Path,
    indexer: &Indexer,
    dir: &str,
    tmp: &Path,
) -> Result<PathBuf, String> {
    let cwd = root.join(dir);
    let in_place = indexer.writes.map(|w| cwd.join(w));
    if in_place.as_ref().is_some_and(|p| p.exists()) {
        return Err("an index.scip is already in the project; left alone".into());
    }
    let ran = run_project(&shell(&indexer.command(root, dir, tmp)), &cwd, BUDGET_SECS);
    let written = in_place.unwrap_or_else(|| tmp.to_path_buf());
    let kept = ran.ok() && written.is_file() && std::fs::rename(&written, tmp).is_ok();
    if kept {
        return Ok(tmp.to_path_buf());
    }
    let _ = std::fs::remove_file(&written);
    Err(ran.last_line().to_string())
}
