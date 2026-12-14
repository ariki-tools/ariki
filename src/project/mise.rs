//! The versions a project pins with mise: a tool listed there runs as `mise x <tool> -- …`,
//! so it is the project's version, and a shim with no global version still starts.

use crate::util::which;
use std::path::Path;

const FILES: [&str; 4] = [
    "mise.toml",
    ".mise.toml",
    "mise/config.toml",
    ".tool-versions",
];

/// The `[tools]` keys of the project's mise config (`.tool-versions` lists one per line).
fn tools(root: &Path) -> Vec<String> {
    let found = FILES
        .iter()
        .find_map(|f| Some((*f, std::fs::read_to_string(root.join(f)).ok()?)));
    let Some((file, text)) = found else {
        return Vec::new();
    };
    let lines: Vec<&str> = if file == ".tool-versions" {
        text.lines().collect()
    } else {
        text.lines()
            .skip_while(|l| l.trim() != "[tools]")
            .skip(1)
            .take_while(|l| !l.trim_start().starts_with('['))
            .collect()
    };
    lines.iter().filter_map(|l| name(l)).collect()
}

/// `go = "1.27"` → go; `"github:sbdchd/squawk" = "2.75.0"` → github:sbdchd/squawk.
fn name(line: &str) -> Option<String> {
    let line = line.trim();
    let key = line.split(['=', ' ']).next()?.trim().trim_matches('"');
    (!key.is_empty() && !line.starts_with('#')).then(|| key.to_string())
}

/// The key that pins `tool` (`squawk` is pinned as `github:sbdchd/squawk`), when mise is
/// installed to run it.
fn key(root: &Path, tool: &str) -> Option<String> {
    let short = |k: &String| k.rsplit(['/', ':']).next() == Some(tool);
    tools(root)
        .into_iter()
        .find(short)
        .filter(|_| which("mise"))
}

/// The project pins `tool` with mise, and mise is installed.
pub fn pinned(root: &Path, tool: &str) -> bool {
    key(root, tool).is_some()
}

/// The command as the project runs it: through mise when it pins the tool.
pub fn command(root: &Path, tool: &str, argv: &[&str]) -> Vec<String> {
    let direct = argv.iter().map(|a| a.to_string());
    let Some(key) = key(root, tool) else {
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
