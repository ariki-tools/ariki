//! The tools a project pins in its mise config, as `(key, version)` pairs.

use std::path::Path;

const FILES: [&str; 4] = [
    "mise.toml",
    ".mise.toml",
    "mise/config.toml",
    ".tool-versions",
];

/// The `[tools]` keys of the project's mise config (`.tool-versions` lists one per line).
pub(super) fn tools(root: &Path) -> Vec<(String, String)> {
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
fn name(line: &str) -> Option<(String, String)> {
    let line = line.split(" #").next()?.trim();
    let key = line.split(['=', ' ']).next()?.trim().trim_matches('"');
    let rest = line.split_once('=').or_else(|| line.split_once(' '))?.1;
    (!key.is_empty() && !line.starts_with('#')).then(|| (key.into(), value(rest)))
}

/// The version in what follows a key: the first quoted string (`"0.69.4"`, also inside
/// `{ version = "0.69.4" }`), else the first bare word (`.tool-versions`).
fn value(rest: &str) -> String {
    let quoted = rest.split('"').nth(1).filter(|_| rest.contains('"'));
    let bare = || rest.split_whitespace().next().unwrap_or("");
    quoted.unwrap_or_else(bare).to_string()
}

#[cfg(test)]
#[path = "mise_tools_test.rs"]
mod tests;
