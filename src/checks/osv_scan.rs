//! Running osv-scanner over lockfiles, as they are now or as a revision has them.

use super::osv_report::{Advisory, advisories, report};
use super::{Source, write_files};
use crate::project::mise;
use crate::util::{run, state_dir};
use std::path::Path;

/// The advisories in `files` (relative to `dir`); Err with the reason it could not scan.
/// No files, no scan: without a lockfile osv-scanner would walk the whole directory.
pub(super) fn scan(root: &Path, dir: &Path, files: &[String]) -> Result<Vec<Advisory>, String> {
    if files.is_empty() {
        return Ok(vec![]);
    }
    let names: Vec<&str> = files.iter().map(String::as_str).collect();
    let mut argv = vec!["osv-scanner", "scan", "--format", "json"];
    names.iter().for_each(|f| argv.extend(["--lockfile", f]));
    let cmd = mise::command(root, "osv-scanner", &argv);
    let cmd: Vec<&str> = cmd.iter().map(String::as_str).collect();
    let out = run(&cmd, dir, 300);
    match out.code {
        0 | 1 => Ok(advisories(&report(&out.text), &names)),
        _ => Err(out.text.lines().next().unwrap_or_default().to_string()),
    }
}

/// The advisories the lockfiles had at `base`, scanned from a scratch copy.
pub(super) fn at_base(root: &Path, base: &str, locks: &[String]) -> Vec<Advisory> {
    let dir = state_dir(root).join(format!("osv-{}", std::process::id()));
    write_files(root, locks, Source::Rev(base), &dir);
    let present = locks.iter().filter(|f| dir.join(f).is_file());
    let found = scan(root, &dir, &present.cloned().collect::<Vec<_>>());
    let _ = std::fs::remove_dir_all(&dir);
    found.unwrap_or_default()
}
