//! Compare two sets of documented facts without disclosing the contents of either.
mod input;
mod output;
use super::table::{self, Row};
mod finding;
use finding::Finding;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn compare(reference: &[Row<'_>], candidate: &[Row<'_>]) -> Vec<Finding> {
    let index: BTreeMap<_, _> = reference.iter().map(|r| (r.code, r)).collect();
    let mut seen = BTreeSet::new();
    let mut findings: Vec<_> = candidate
        .iter()
        .filter_map(|row| {
            let expected = index.get(row.code).copied();
            Finding::inspect(row, expected, !seen.insert(row.code))
        })
        .collect();
    let missing = reference.iter().filter(|r| !seen.contains(r.code));
    findings.extend(missing.map(Finding::missing));
    findings
}

pub(super) fn check(path: &Path, json: bool) -> u8 {
    let mut source = Vec::new();
    let mut text = Vec::new();
    let reference = match input::reference(path, &mut source) {
        Ok(rows) => rows,
        Err(reason) => return output::incomplete(json, "reference", reason),
    };
    let candidate = match table::stdin(&mut text).and_then(input::validate) {
        Ok(rows) => rows,
        Err(reason) => return output::incomplete(json, "candidate", reason),
    };
    output::report(json, reference.len(), &compare(&reference, &candidate))
}
