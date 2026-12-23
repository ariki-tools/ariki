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
    for lock in locks {
        record(&mut res, lock, new_in(root, base, lock));
    }
    res
}

fn record(res: &mut Findings, lock: &str, result: Result<Vec<String>, String>) {
    match result {
        Ok(lines) => res.problems.extend(lines),
        Err(why) => {
            let reason = format!("osv-scanner could not scan {lock}, skipped: {why}");
            res.skipped("osv-scanner", reason);
        }
    }
}

/// What one lockfile adds since `base`; a scan that fails, now or at the base, is an Err,
/// never a comparison against nothing.
fn new_in(root: &Path, base: &str, lock: &str) -> Result<Vec<String>, String> {
    let now = scan(root, root, lock)?;
    Ok(added(&now, &at_base(root, base, lock)?))
}

#[cfg(test)]
#[path = "osv_test.rs"]
mod tests;
