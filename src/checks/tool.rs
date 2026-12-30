//! Running one checking tool: through mise when the project pins it, its findings as
//! problems, and a tool that cannot start as a note, never as a finding.

mod biome;
use super::Findings;
use crate::project::mise;
use crate::util::{Output, run};
use std::path::Path;

/// A tool's name and the command that runs it; file arguments are appended.
pub(super) type Linter = (&'static str, &'static [&'static str]);

/// A tool that cannot start is not a finding: a missing program, or a version manager's shim
/// with no version for this directory (mise, asdf).
pub(super) fn unavailable(code: i32, text: &str) -> bool {
    const SIGNS: [&str; 6] = [
        "No version is set for shim",
        "No version is set for command",
        "is not installed",
        "are not trusted",
        "unknown flag",
        "failed to install",
    ];
    code == 127 || SIGNS.iter().any(|s| text.contains(s))
}

/// Tools that answer with the files they would change, and exit 0 all the same.
const LISTS: [&str; 2] = ["gofmt", "shfmt"];

/// Exit 0, and for a listing tool, nothing listed.
fn passed(tool: &str, out: &Output) -> bool {
    out.ok() && !(LISTS.contains(&tool) && !out.text.trim().is_empty())
}

/// One tool run over `args` from `cwd`, through mise when the project pins it. Its findings
/// fail; a tool that cannot start is a note.
pub(super) fn run_tool(root: &Path, cwd: &Path, (tool, argv): Linter, args: &[&str]) -> Findings {
    let argv = mise::command(root, tool.split(' ').next().unwrap_or(tool), argv);
    let cmd: Vec<&str> = argv
        .iter()
        .map(String::as_str)
        .chain(args.iter().copied())
        .collect();
    let out = run(&cmd, cwd, 120);
    if tool == "biome" && biome::excluded(cwd, &cmd, &out) {
        return biome::notice(args.len());
    }
    findings(tool, args, out)
}

fn findings(tool: &'static str, args: &[&str], out: Output) -> Findings {
    let mut res = Findings::default();
    let first = out.text.lines().next().unwrap_or("");
    match (passed(tool, &out), unavailable(out.code, &out.text)) {
        (true, _) => {}
        (_, true) => res.skipped(tool, format!("{tool} could not start, skipped: {first}")),
        _ if out.text.is_empty() => res.fail(format!("[{tool}] failed on: {}", args.join(" "))),
        _ => res.fail(format!(
            "[{tool}] {}",
            out.text.replace('\n', &format!("\n[{tool}] "))
        )),
    }
    res
}

#[cfg(test)]
#[path = "tool_test.rs"]
mod tests;
