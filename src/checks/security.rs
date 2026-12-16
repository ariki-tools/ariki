//! The security scanners of the push tier, on what the push changes: opengrep with the
//! project's rules, trivy for containers, infrastructure and dependencies, and for the
//! dependencies osv-scanner and cargo-deny.

use super::Findings;
use crate::util::git;
use std::path::Path;

/// The files the push adds or changes that are still there.
fn changed(root: &Path, base: &str) -> Vec<String> {
    let args = [
        "diff",
        "-z",
        "--name-only",
        "--diff-filter=ACMR",
        base,
        "HEAD",
    ];
    let names = git(&args, root);
    let exist = |f: &&str| !f.is_empty() && root.join(f).is_file();
    names.split('\0').filter(exist).map(String::from).collect()
}

/// Required SAST scans the project. Other scanners use the changes since `base`.
pub fn security(root: &Path, base: &str, checks: &crate::config::Checks) -> Findings {
    if !checks.security {
        return Findings::default();
    }
    let files = changed(root, base);
    let mut res = match checks.required_sast {
        Some(scanner) => super::sast::required(root, scanner),
        None => super::sast::opengrep(root, base, &files),
    };
    res.extend(super::trivy::trivy(root, &files));
    res.extend(super::osv::osv(root, base, &files));
    res.extend(super::deny::cargo_deny(root, &files));
    res
}
