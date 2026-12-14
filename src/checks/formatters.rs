//! Which formatter each kind of file goes through, as the project chose it, and running one
//! from stdin to stdout.

use super::lint::JS_KINDS;
use crate::project::Style;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};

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

/// The formatter, started in the project with the path filled in.
fn spawn(root: &Path, argv: Formatter, file: &str) -> Option<Child> {
    let local = root.join(argv[0]);
    let program = if local.is_file() {
        local
    } else {
        argv[0].into()
    };
    Command::new(program)
        .args(argv[1..].iter().map(|a| a.replace("{file}", file)))
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

/// `text` as the formatter writes it; None when it cannot (not installed, syntax error).
pub(super) fn formatted(root: &Path, argv: Formatter, file: &str, text: &str) -> Option<String> {
    let mut child = spawn(root, argv, file)?;
    let mut pipe = child.stdin.take()?;
    let input = text.to_string();
    let feed = std::thread::spawn(move || pipe.write_all(input.as_bytes()));
    let out = child.wait_with_output().ok()?;
    let _ = feed.join();
    let result = String::from_utf8(out.stdout).ok()?;
    (out.status.success() && !result.is_empty()).then_some(result)
}

#[cfg(test)]
#[path = "formatters_test.rs"]
mod tests;
