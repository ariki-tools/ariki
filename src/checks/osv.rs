//! osv-scanner at push, when the project chose it (an osv-scanner.toml, or pinned in mise)
//! and the push changes a lockfile: the known vulnerabilities the push adds, each judged
//! against the lockfile as the base has it. It asks osv.dev about the packages, as it does
//! in the project's CI.

use super::Findings;
use super::locks::is_lockfile;
use super::osv_report::Advisory;
use super::osv_scan::{at_base, scan};
use crate::project::{mise, nearest};
use std::collections::BTreeSet;
use std::path::Path;

pub(super) const CONFIG: [&str; 1] = ["osv-scanner.toml"];

fn chosen(root: &Path, file: &str) -> bool {
    nearest(root, file, &CONFIG).is_some() || mise::pinned(root, "osv-scanner")
}

/// What `now` has that `was` did not, as report lines.
fn added(now: &[Advisory], was: &[Advisory]) -> Vec<String> {
    let old: BTreeSet<_> = was.iter().map(Advisory::key).collect();
    let new = now.iter().filter(|a| !old.contains(&a.key()));
    new.map(Advisory::line).collect()
}

/// The vulnerabilities the push adds to the lockfiles it changes since `base`.
pub fn osv(root: &Path, base: &str, files: &[String]) -> Findings {
    let mut res = Findings::default();
    let locks = files.iter().filter(|f| is_lockfile(f) && chosen(root, f));
    let locks: Vec<String> = locks.cloned().collect();
    match scan(root, root, &locks) {
        Ok(now) => added(&now, &at_base(root, base, &locks))
            .into_iter()
            .for_each(|l| res.fail(l)),
        Err(why) => res.note(format!("osv-scanner could not scan, skipped: {why}")),
    }
    res
}

#[cfg(test)]
#[path = "osv_test.rs"]
mod tests;
