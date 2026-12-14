//! The other side of a change: the files as `base` has them, and the lines the change adds.

use super::scan::{Caller, Scan, scan};
use crate::checks::{Source, added_ranges, covers, write_files};
use crate::util::{git, state_dir};
use std::collections::BTreeMap;
use std::path::Path;

/// The changed files as `base` has them, scanned from a scratch copy.
pub fn scan_base(root: &Path, base: &str, files: &[String]) -> Scan {
    let dir = state_dir(root).join(format!("graph-{}", std::process::id()));
    write_files(root, files, Source::Rev(base), &dir);
    let found = scan(&dir, files);
    let _ = std::fs::remove_dir_all(&dir);
    found
}

/// Whether a call sits on a line the change wrote, file by file, asking git once per file.
pub struct Fresh<'a> {
    root: &'a Path,
    base: &'a str,
    changed: &'a [String],
    seen: BTreeMap<String, Option<Vec<(usize, usize)>>>,
}

impl<'a> Fresh<'a> {
    pub fn new(root: &'a Path, base: &'a str, changed: &'a [String]) -> Self {
        let seen = BTreeMap::new();
        Fresh {
            root,
            base,
            changed,
            seen,
        }
    }

    /// The lines `file` adds; `None` (all of it) when `base` does not have it.
    fn ranges(&self, file: &str) -> Option<Vec<(usize, usize)>> {
        let spec = format!("{}:{file}", self.base);
        let known = !git(&["cat-file", "-t", &spec], self.root).is_empty();
        let diff = || git(&["diff", "-U0", self.base, "--", file], self.root);
        known.then(|| added_ranges(&diff()))
    }

    pub fn touched(&mut self, c: &Caller) -> bool {
        if !self.changed.contains(&c.file) {
            return false;
        }
        if !self.seen.contains_key(&c.file) {
            let ranges = self.ranges(&c.file);
            self.seen.insert(c.file.clone(), ranges);
        }
        covers(&self.seen[&c.file], c.line)
    }
}
