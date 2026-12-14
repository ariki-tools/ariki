//! The security scanners of the push tier, on what the push changes: opengrep with the
//! project's rules, and trivy for containers, infrastructure and dependencies.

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

/// When `enabled`, opengrep and trivy over the files the push changes since `base`.
pub fn security(root: &Path, base: &str, enabled: bool) -> Findings {
    if !enabled {
        return Findings::default();
    }
    let files = changed(root, base);
    let mut res = super::sast::opengrep(root, base, &files);
    res.extend(super::trivy::trivy(root, &files));
    res
}
