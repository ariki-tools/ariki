//! `ariki doctor`'s list of the stack tools the repository chose, with their pinned versions.

use crate::checks::{Choice, choices};
use std::path::Path;

fn line(c: &Choice) -> String {
    let pin = c.pin.as_ref().map(|v| format!("mise {v}"));
    let how: Vec<String> = c.config.iter().cloned().chain(pin).collect();
    let (mark, state) = match c.installed {
        true => ("✓", ""),
        false => ("✗", " · not installed: `ariki setup` or `mise install`"),
    };
    format!("  {mark} {:14} {}{state}", c.tool, how.join(" · "))
}

pub(super) fn stack_lines(root: &Path) -> Vec<String> {
    let chosen = choices(root);
    let head = "stack tools (chosen by a config or a mise pin; they run on touched files)";
    let mut out = vec![format!("  {head}")];
    out.extend(chosen.iter().map(line));
    if chosen.is_empty() {
        out.push(
            "  · none: a .golangci.yml, buf.yaml, trivy.yaml or a mise pin turns one on".into(),
        );
    }
    out
}

#[cfg(test)]
#[path = "stack_lines_test.rs"]
mod tests;
