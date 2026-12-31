//! A merge starts from two versions of each file. Charge it only for being worse than both.
use super::{Measure, Source, file_scores, functions, materialize};
use crate::util::merge_heads;
use std::collections::HashMap;
use std::hash::Hash;
use std::path::Path;

/// Move each old value toward `other` when `lenient` prefers it.
fn widen<K: Eq + Hash, V: Copy>(
    old: &mut HashMap<K, V>,
    other: HashMap<K, V>,
    lenient: impl Fn(V, V) -> V,
) {
    for (key, value) in other {
        let kept = old.entry(key).or_insert(value);
        *kept = lenient(*kept, value);
    }
}

pub(super) fn add(measured: &mut Measure, root: &Path, files: &[String], tmp: &Path) -> Option<()> {
    for head in merge_heads(root) {
        let dir = tmp.join(&head);
        std::fs::create_dir_all(&dir).ok()?;
        materialize(root, files, Source::Rev(&head), &dir);
        widen(&mut measured.old_scores, file_scores(&dir), f64::min);
        widen(&mut measured.old_fns, functions(&dir), u64::max);
    }
    Some(())
}
