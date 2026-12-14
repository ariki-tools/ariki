//! Which functions a change altered for its callers: removed, or given another signature.

use super::scan::Def;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Removed,
    Signature,
}

/// A function the change altered and where it was (removed) or is (re-signed).
#[derive(Debug, Clone, PartialEq)]
pub struct Altered {
    pub name: String,
    pub kind: Kind,
    pub at: String,
}

fn signatures(defs: &[Def]) -> Signatures<'_> {
    let mut map = Signatures::new();
    for d in defs {
        map.entry(&d.name).or_default().insert(&d.signature);
    }
    map
}

fn place(defs: &[Def], name: &str) -> String {
    let def = defs.iter().find(|d| d.name == name);
    def.map(|d| format!("{}:{}", d.file, d.start))
        .unwrap_or_default()
}

type Signatures<'a> = BTreeMap<&'a str, BTreeSet<&'a str>>;

/// Removed when no changed file defines it now, re-signed when its signatures differ.
fn kind_of(now: &Signatures, name: &str, was: &BTreeSet<&str>) -> Option<Kind> {
    match now.get(name) {
        None => Some(Kind::Removed),
        Some(is) => (is != was).then_some(Kind::Signature),
    }
}

/// Names removed from the changed files, or defined there with another signature.
pub fn altered(before: &[Def], after: &[Def]) -> Vec<Altered> {
    let now = signatures(after);
    let judge = |(name, was): (&&str, &BTreeSet<&str>)| {
        let kind = kind_of(&now, name, was)?;
        let defs = if kind == Kind::Removed { before } else { after };
        let at = place(defs, name);
        let name = name.to_string();
        Some(Altered { name, kind, at })
    };
    signatures(before).iter().filter_map(judge).collect()
}

#[cfg(test)]
#[path = "altered_test.rs"]
mod tests;
