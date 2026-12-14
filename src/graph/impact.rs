//! What a change reaches beyond itself: the calls of functions it removed or re-signed that
//! it left as they were.

use super::altered::{Altered, Kind, altered};
use super::base::{Fresh, scan_base};
use super::rules::supported;
use super::scan::{Caller, Scan, scan};
use super::{available, mentioning};
use std::path::Path;

/// A function the change altered, where it was, and the calls the change left as they were;
/// for a name too common to follow, no calls and `common`.
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub name: String,
    pub kind: Kind,
    pub at: String,
    pub callers: Vec<Caller>,
    pub common: bool,
}

fn changed_defs(root: &Path, base: &str, files: &[String]) -> Vec<Altered> {
    if files.is_empty() || !available() {
        return vec![];
    }
    let before = scan_base(root, base, files);
    altered(&before.defs, &scan(root, files).defs)
}

/// A name defined more than once can't be followed by name; a removed one that is still
/// defined somewhere was moved.
pub fn followable(wide: &Scan, a: &Altered) -> bool {
    let defined = wide.defs.iter().filter(|d| d.name == a.name).count();
    match a.kind {
        Kind::Removed => defined == 0,
        Kind::Signature => defined == 1,
    }
}

fn effect(a: Altered, wide: &Scan, fresh: &mut Fresh) -> Option<Effect> {
    if !followable(wide, &a) {
        return None;
    }
    let mut callers = wide.callers(&a.name);
    callers.retain(|c| !fresh.touched(c));
    (!callers.is_empty()).then(|| told(a, callers))
}

fn told(a: Altered, callers: Vec<Caller>) -> Effect {
    let Altered { name, kind, at } = a;
    let common = callers.is_empty();
    Effect {
        name,
        kind,
        at,
        callers,
        common,
    }
}

/// Files mentioning a name past which it is too common to follow by name.
pub const COMMON: usize = 200;

fn rare(root: &Path, a: &Altered) -> bool {
    mentioning(root, &[&a.name]).len() <= COMMON
}

/// What name matching finds: removed and re-signed functions, and their callers.
pub(super) fn by_name(root: &Path, base: &str, files: &[String]) -> Vec<Effect> {
    if base.starts_with('-') {
        return vec![];
    }
    let files: Vec<String> = files.iter().filter(|f| supported(f)).cloned().collect();
    let (changed, common): (Vec<_>, Vec<_>) = changed_defs(root, base, &files)
        .into_iter()
        .partition(|a| rare(root, a));
    let names: Vec<&str> = changed.iter().map(|c| c.name.as_str()).collect();
    let wide = match names.is_empty() {
        true => Scan::default(),
        false => scan(root, &mentioning(root, &names)),
    };
    let mut fresh = Fresh::new(root, base, &files);
    let found = changed
        .into_iter()
        .filter_map(|a| effect(a, &wide, &mut fresh));
    found
        .chain(common.into_iter().map(|a| told(a, vec![])))
        .collect()
}

#[cfg(test)]
#[path = "impact_test.rs"]
mod tests;
