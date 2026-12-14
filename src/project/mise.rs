//! The versions a project pins with mise: a tool listed there runs as `mise x <tool> -- …`,
//! so it is the project's version, and a shim with no global version still starts.

use super::mise_tools::tools;
use crate::util::which;
use std::path::Path;

/// The key that pins `tool` (`squawk` is pinned as `github:sbdchd/squawk`), when mise is
/// installed to run it.
fn pin(root: &Path, tool: &str) -> Option<(String, String)> {
    let short = |(k, _): &(String, String)| k.rsplit(['/', ':']).next() == Some(tool);
    tools(root)
        .into_iter()
        .find(short)
        .filter(|_| which("mise"))
}

/// The version the project pins for `tool` (`trivy = "0.77.0"`, `trivy 0.77.0`).
pub fn version(root: &Path, tool: &str) -> Option<String> {
    pin(root, tool).map(|(_, version)| version)
}

/// The project pins `tool` with mise, and mise is installed.
pub fn pinned(root: &Path, tool: &str) -> bool {
    pin(root, tool).is_some()
}

/// The command as the project runs it: through mise when it pins the tool.
pub fn command(root: &Path, tool: &str, argv: &[&str]) -> Vec<String> {
    let direct = argv.iter().map(|a| a.to_string());
    let Some((key, _)) = pin(root, tool) else {
        return direct.collect();
    };
    // Never install from a hook: a missing pinned tool is reported, not downloaded.
    let prefix = ["env", "MISE_EXEC_AUTO_INSTALL=0", "mise", "x"].map(String::from);
    let prefix = prefix.into_iter().chain([key, "--".into()]);
    prefix.chain(direct).collect()
}

#[cfg(test)]
#[path = "mise_test.rs"]
mod tests;
