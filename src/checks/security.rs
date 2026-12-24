//! The security scanners of the push tier, on what the push changes: opengrep with the
//! project's rules, trivy for containers, infrastructure and dependencies, and for the
//! dependencies osv-scanner and cargo-deny.

use super::Findings;
use crate::util::git_output;
use std::path::Path;

/// The files the push adds or changes that are still there.
fn changed(root: &Path, base: &str) -> Option<Vec<String>> {
    let args = [
        "diff",
        "-z",
        "--name-only",
        "--diff-filter=ACMR",
        base,
        "HEAD",
    ];
    let out = git_output(&args, root, 60);
    if !out.ok() {
        return None;
    }
    let names = out.text;
    let exist = |f: &&str| !f.is_empty() && root.join(f).is_file();
    Some(names.split('\0').filter(exist).map(String::from).collect())
}

/// Required SAST scans the project. Other scanners use the changes since `base`.
pub fn security(root: &Path, base: &str, checks: &crate::config::Checks) -> Findings {
    if !checks.security {
        return Findings::default();
    }
    let Some(files) = changed(root, base) else {
        let mut res = Findings::default();
        res.fail("Cannot determine the security scan range.".into());
        return res;
    };
    let mut res = match checks.required_sast {
        Some(scanner) => super::sast::required(root, scanner),
        None => super::sast::opengrep(root, base, &files),
    };
    res.extend(super::trivy::trivy(root, &files));
    res.extend(super::osv::osv(root, base, &files));
    res.extend(super::deny::cargo_deny(root, &files));
    res
}
