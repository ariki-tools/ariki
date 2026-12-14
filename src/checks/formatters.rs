//! Which formatter each kind of file goes through, as the project chose it, and running one
//! from stdin to stdout.

use super::lint::JS_KINDS;
use crate::project::{Style, mise};
use crate::util::{command, reader, wait};
use std::io::Write;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

/// Reads the file on stdin, writes it formatted on stdout. `{file}` becomes the path, so the
/// tool applies the project's config and excludes.
pub(super) type Formatter = &'static [&'static str];

const RUFF: Formatter = &[
    "ruff",
    "format",
    "--quiet",
    "--force-exclude",
    "--stdin-filename",
    "{file}",
    "-",
];
const BLACK: Formatter = &["black", "--quiet", "--stdin-filename", "{file}", "-"];
const RUSTFMT: Formatter = &["rustfmt", "--edition", "2024"];
const GOFMT: Formatter = &["gofmt"];
const PRETTIER: Formatter = &["node_modules/.bin/prettier", "--stdin-filepath", "{file}"];
const BIOME: Formatter = &["biome", "format", "--stdin-file-path={file}"];
const SHFMT: Formatter = &["shfmt", "--filename", "{file}"];

/// The lint table's format checks: after `format` they have nothing to say.
pub(super) const CHECKS: [&str; 6] = [
    "ruff format",
    "black",
    "rustfmt",
    "gofmt",
    "prettier",
    "shfmt",
];

/// The project's formatter for a kind of file.
pub(super) fn formatter(kind: &str, style: &Style) -> Option<Formatter> {
    if JS_KINDS.contains(&kind) {
        return js_formatter(style);
    }
    if ["sh", "bash"].contains(&kind) {
        return style.shfmt.then_some(SHFMT);
    }
    let python = if style.black_not_ruff() { BLACK } else { RUFF };
    let by_kind = [("py", python), ("rs", RUSTFMT), ("go", GOFMT)];
    by_kind
        .into_iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, f)| f)
}

/// JavaScript is formatted only when the project chose prettier or biome: ariki imposes no
/// style of its own there.
fn js_formatter(style: &Style) -> Option<Formatter> {
    let chosen = [(style.prettier, PRETTIER), (style.biome, BIOME)];
    chosen.into_iter().find(|(on, _)| *on).map(|(_, f)| f)
}

/// The program: only a path with a `/` is the project's own copy, so a file named `ruff` in
/// the repository never runs in place of the tool; a tool the project pins runs through mise.
fn program(root: &Path, argv: Formatter) -> Vec<String> {
    if argv[0].contains('/') {
        return vec![root.join(argv[0]).to_string_lossy().into_owned()];
    }
    mise::command(root, argv[0], &argv[..1])
}

/// `text` as the formatter writes it; None when it cannot (not installed, syntax error,
/// slower than 10 s).
pub(super) fn formatted(root: &Path, argv: Formatter, file: &str, text: &str) -> Option<String> {
    let args = argv[1..].iter().map(|a| a.replace("{file}", file));
    let cmd: Vec<String> = program(root, argv).into_iter().chain(args).collect();
    let cmd: Vec<&str> = cmd.iter().map(String::as_str).collect();
    filter(&cmd, root, text, 10)
}

/// A filter's exact stdout (not trimmed, no stderr): None when it fails, prints nothing or
/// runs past `secs` (then it is killed).
fn filter(cmd: &[&str], cwd: &Path, input: &str, secs: u64) -> Option<String> {
    let mut child = command(cmd, Some(cwd), true)
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut pipe = child.stdin.take()?;
    let input = input.to_string();
    std::thread::spawn(move || pipe.write_all(input.as_bytes()));
    let out = reader(child.stdout.take()?);
    let code = wait(&mut child, Duration::from_secs(secs));
    let text = out.join().ok()?;
    (code == Some(0) && !text.is_empty()).then_some(text)
}

#[cfg(test)]
#[path = "formatters_test.rs"]
mod tests;
