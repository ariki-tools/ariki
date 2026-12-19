//! Verify tools in the active shell after installation.
use super::Tool;
use crate::util::{run, which};
use std::path::Path;
/// (major, minor) of the first version number a tool prints.
pub fn version(bin: &str, flag: &str) -> Option<(u32, u32)> {
    let out = run(&[bin, flag], Path::new("."), 10);
    if !out.ok() {
        return None;
    }
    let word = out
        .text
        .split_whitespace()
        .find(|w| w.chars().next().is_some_and(|c| c.is_ascii_digit()))?;
    let mut parts = word
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|p| p.parse().ok());
    Some((parts.next()?, parts.next().unwrap_or(0)))
}

/// Why a present tool still needs attention.
pub(super) fn outdated(tool: &Tool) -> Option<String> {
    let (flag, min) = match tool.bin {
        "git" => ("--version", (2, 54)),
        "km" => ("--version", (0, 53)),
        _ => return None,
    };
    let Some(found) = version(tool.bin, flag) else {
        return Some(format!("{} version probe failed", tool.bin));
    };
    (found < min).then(|| {
        format!(
            "{} {}.{} is older than {}.{}",
            tool.bin, found.0, found.1, min.0, min.1
        )
    })
}

pub(super) fn usable(tool: &Tool) -> bool {
    if !which(tool.bin) {
        return false;
    }
    match tool.bin {
        "km" | "git" => outdated(tool).is_none(),
        name => run(&[name, version_flag(name)], Path::new("."), 10).ok(),
    }
}

pub(crate) fn version_flag(name: &str) -> &str {
    match name {
        "gitleaks" => "version",
        "actionlint" => "-version",
        _ => "--version",
    }
}
