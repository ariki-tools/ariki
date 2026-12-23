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
    let out = invoke(root, &args, text, deadline, 120)?;
    if !matches!(out.code, 0 | 1) {
        return Err("Cannot run RuboCop. Check installation and configuration.");
    }
    let mut issues = parse(&out.text, file, text, out.code)?;
    super::scope::assign(root, text, &mut issues, deadline)?;
    Ok(issues)
}

pub(super) fn invoke(
    root: &Path,
    args: &[&str],
    text: &[u8],
    deadline: std::time::Instant,
    limit: u64,
) -> Result<crate::util::Output, &'static str> {
    let argv = mise::command(root, args[0], args);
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
    Ok(execute(child, args[0], Some(text), remaining.min(limit)))
}
