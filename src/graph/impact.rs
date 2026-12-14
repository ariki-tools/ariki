//! What a change reaches beyond itself: the calls of functions it removed or re-signed that
//! it left as they were.

use super::altered::{Altered, Kind, altered};
use super::base::{Fresh, scan_base};
use super::rules::supported;
use super::scan::{Caller, Scan, scan};
use super::{available, mentioning};
use std::path::Path;

/// A function the change altered, where it was, and the calls the change left as they were.
#[derive(Debug, Clone, PartialEq)]
pub struct Effect {
    pub name: String,
    pub kind: Kind,
    pub at: String,
    pub callers: Vec<Caller>,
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
    let Altered { name, kind, at } = a;
    (!callers.is_empty()).then_some(Effect {
        name,
        kind,
        at,
        callers,
    })
}

/// Files mentioning a name past which it is too common to follow by name.
const COMMON: usize = 200;

fn rare(root: &Path, a: &Altered) -> bool {
    mentioning(root, &[&a.name]).len() <= COMMON
}

/// What the changes to `files` since `base` leave for callers to absorb.
pub fn impact(root: &Path, base: &str, files: &[String]) -> Vec<Effect> {
    let files: Vec<String> = files.iter().filter(|f| supported(f)).cloned().collect();
    let mut changed = changed_defs(root, base, &files);
    changed.retain(|a| rare(root, a));
    let names: Vec<&str> = changed.iter().map(|c| c.name.as_str()).collect();
    if names.is_empty() {
        return vec![];
    }
    let wide = scan(root, &mentioning(root, &names));
    let mut fresh = Fresh::new(root, base, &files);
    let found = changed.into_iter();
    found.filter_map(|a| effect(a, &wide, &mut fresh)).collect()
}

#[cfg(test)]
#[path = "impact_test.rs"]
mod tests;
