//! Trivy releases that must never run: those published by the March 2026 compromise.

use crate::project::mise;
use std::path::Path;

/// Releases published by the March 2026 compromise (GHSA-69fq-xp46-6x23).
const COMPROMISED: [&str; 3] = ["0.69.4", "0.69.5", "0.69.6"];
/// A compromised release, told without running it: from the mise pin, or from the path the
/// binary is installed at (Homebrew and mise keep the version in it).
pub(super) fn compromised(root: &Path) -> Option<&'static str> {
    let installed = std::env::var_os("PATH").and_then(|paths| {
        let found = std::env::split_paths(&paths)
            .map(|d| d.join("trivy"))
            .find(|p| p.is_file());
        found.and_then(|p| p.canonicalize().ok())
    });
    let installed = installed.map(|p| p.display().to_string());
    refused(&[mise::version(root, "trivy"), installed])
}

/// The compromised release any of these names, if one does.
fn refused(names: &[Option<String>]) -> Option<&'static str> {
    let names = names.iter().flatten();
    let mut bad = names.flat_map(|n| COMPROMISED.iter().filter(move |v| n.contains(*v)));
    bad.next().copied()
}

#[cfg(test)]
#[path = "trivy_guard_test.rs"]
mod tests;
