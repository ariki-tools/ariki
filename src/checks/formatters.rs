//! Which formatter each kind of file goes through, as the project chose it, and running one
//! from stdin to stdout.

use super::lint::JS_KINDS;
use crate::project::Style;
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

/// The lint table's format checks: after `format` they have nothing to say.
pub(super) const CHECKS: [&str; 5] = ["ruff format", "black", "rustfmt", "gofmt", "prettier"];

/// The project's formatter for a kind of file.
pub(super) fn formatter(kind: &str, style: &Style) -> Option<Formatter> {
    if JS_KINDS.contains(&kind) {
        return js_formatter(style);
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

/// `text` as the formatter writes it; None when it cannot (not installed, syntax error,
/// slower than 10 s). Only a path with a `/` is the project's own copy: a file named `ruff`
/// in the repository never runs in place of the tool.
pub(super) fn formatted(root: &Path, argv: Formatter, file: &str, text: &str) -> Option<String> {
    let local = argv[0].contains('/');
    let program = if local {
        root.join(argv[0]).to_string_lossy().into_owned()
    } else {
        argv[0].to_string()
    };
    let args: Vec<String> = argv[1..]
        .iter()
        .map(|a| a.replace("{file}", file))
        .collect();
    let cmd: Vec<&str> = std::iter::once(program.as_str())
        .chain(args.iter().map(String::as_str))
        .collect();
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
