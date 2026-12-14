//! The tools a project chose, for `ariki doctor`: each stack profile, shfmt, opengrep, trivy,
//! osv-scanner and cargo-deny, by the config that chooses it anywhere in the repository or by
//! a mise pin.

use super::stacks::PROFILES;
use super::{osv, sast, trivy};
use crate::project::{mise, shfmt_editorconfig};
use crate::util::{git, run, which};
use std::path::Path;

/// A tool the project chose: the file that chose it, its mise pin, whether it can run (for a
/// pinned tool, mise has that version).
#[derive(Debug, PartialEq)]
pub struct Choice {
    pub tool: &'static str,
    pub config: Option<String>,
    pub pin: Option<String>,
    pub installed: bool,
}

fn candidates() -> Vec<(&'static str, &'static [&'static str])> {
    let mut all: Vec<_> = PROFILES.iter().map(|p| (p.tool, p.config)).collect();
    all.extend([
        ("opengrep", &sast::RULES[..]),
        ("trivy", &trivy::CONFIG[..]),
        ("osv-scanner", &osv::CONFIG[..]),
        ("cargo-deny", &["deny.toml"][..]),
    ]);
    all
}

/// A name with a `/` is a path from the root or a folder; any other is a file or folder name.
pub(super) fn named(file: &str, name: &str) -> bool {
    match name.contains('/') {
        true => file == name || file.ends_with(&format!("/{name}")),
        false => file.split('/').any(|part| part == name),
    }
}

fn found(files: &[&str], names: &[&str]) -> Option<String> {
    let chooses = |f: &&&str| names.iter().any(|n| named(f, n));
    files.iter().find(chooses).map(|f| f.to_string())
}

fn choice(root: &Path, tool: &'static str, config: Option<String>) -> Option<Choice> {
    let pin = mise::version(root, tool);
    let installed = match pin {
        Some(_) => run(&["mise", "which", tool], root, 10).ok(),
        None => which(tool),
    };
    (config.is_some() || pin.is_some()).then_some(Choice {
        tool,
        config,
        pin,
        installed,
    })
}

/// The tools this repository chose, in ariki's order.
pub fn choices(root: &Path) -> Vec<Choice> {
    let listed = git(&["ls-files", "-co", "--exclude-standard"], root);
    let files: Vec<&str> = listed.lines().collect();
    let editorconfig = shfmt_editorconfig(root).then(|| ".editorconfig".to_string());
    let each = candidates().into_iter();
    let mut out: Vec<Choice> = each
        .filter_map(|(tool, names)| choice(root, tool, found(&files, names)))
        .collect();
    out.extend(choice(root, "shfmt", editorconfig));
    out
}

#[cfg(test)]
#[path = "choices_test.rs"]
mod tests;
