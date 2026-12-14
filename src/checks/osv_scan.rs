//! Running osv-scanner over lockfiles, as they are now or as a revision has them.

use super::osv_report::{Advisory, advisories, report};
use super::{Source, write_files};
use crate::project::mise;
use crate::util::{run, state_dir};
use std::path::Path;

/// The advisories of one lockfile (relative to `dir`); Err with the reason it could not
/// scan. One file per run, so a format osv-scanner cannot read never hides the others.
pub(super) fn scan(root: &Path, dir: &Path, lock: &str) -> Result<Vec<Advisory>, String> {
    let argv = [
        "osv-scanner",
        "scan",
        "--format",
        "json",
        "--lockfile",
        lock,
    ];
    let cmd = mise::command(root, "osv-scanner", &argv);
    let cmd: Vec<&str> = cmd.iter().map(String::as_str).collect();
    let out = run(&cmd, dir, 300);
    match out.code {
        0 | 1 => Ok(advisories(&report(&out.text), &[lock])),
        _ => Err(out.text.lines().next().unwrap_or_default().to_string()),
    }
}

/// The advisories the lockfile had at `base`, from a fresh scratch copy; none when the base
/// did not have it, Err when it could not be scanned.
pub(super) fn at_base(root: &Path, base: &str, lock: &str) -> Result<Vec<Advisory>, String> {
    let dir = state_dir(root).join(format!("osv-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    write_files(root, &[lock.to_string()], Source::Rev(base), &dir);
    let found = match dir.join(lock).is_file() {
        true => scan(root, &dir, lock),
        false => Ok(vec![]),
    };
    let _ = std::fs::remove_dir_all(&dir);
    found
}
