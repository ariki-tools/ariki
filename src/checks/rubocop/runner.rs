//! Run the pinned RuboCop with raw snapshot bytes and a shared deadline.
use super::{Issues, parse};
use crate::project::mise;
use crate::util::{command, execute};
use std::path::Path;
use std::process::Stdio;

pub(super) fn scan(
    root: &Path,
    file: &str,
    text: &[u8],
    deadline: std::time::Instant,
) -> Result<Issues, &'static str> {
    let path = format!("./{file}");
    let args = [
        "rubocop",
        "--format",
        "json",
        "--force-exclusion",
        "--stdin",
        &path,
    ];
    let argv = mise::command(root, "rubocop", &args);
    let cmd: Vec<_> = argv.iter().map(String::as_str).collect();
    let mut child = command(&cmd, Some(root), true);
    // RuboCop prints configuration notices to stderr even on success.
    child.stderr(Stdio::null());
    let remaining = deadline
        .saturating_duration_since(std::time::Instant::now())
        .as_secs();
    if remaining == 0 {
        return Err("Progressive lint timed out.");
    }
    let out = execute(child, "rubocop", Some(text), remaining.min(120));
    if !matches!(out.code, 0 | 1) {
        return Err("Cannot run RuboCop. Check installation and configuration.");
    }
    parse(&out.text, file, text, out.code)
}
