//! Inputs for kimün patch mode. A partial working copy must not relax the index.
use crate::util::{git_output, run};
use std::path::Path;

pub(super) fn required(root: &Path, enabled: bool) -> Result<bool, &'static str> {
    if enabled {
        return Ok(true);
    }
    if unchanged(root, &[".ariki.toml"]) {
        return Ok(false);
    }
    let staged = std::process::Command::new("git")
        .args(["show", ":.ariki.toml"])
        .current_dir(root)
        .output()
        .map_err(|_| "Cannot read the staged .ariki.toml.")?;
    if !staged.status.success() {
        return Err("Cannot read the staged .ariki.toml.");
    }
    let text = std::str::from_utf8(&staged.stdout).map_err(|_| "Invalid staged .ariki.toml.")?;
    crate::config::parse(text)
        .map(|c| c.gate.stale_docs)
        .map_err(|_| "Invalid staged .ariki.toml.")
}

pub(super) fn patch(root: &Path) -> Result<String, &'static str> {
    require_staged_rules(root)?;
    let output = tempfile::NamedTempFile::new().map_err(|_| "Cannot create a temporary diff.")?;
    let path = output.path().to_str().ok_or("Invalid temporary path.")?;
    let diff = run(
        &[
            "git",
            "diff",
            "--cached",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--unified=0",
            "--no-renames",
            &format!("--output={path}"),
        ],
        root,
        30,
    );
    if !diff.ok() {
        return Err("Could not read the staged diff.");
    }
    std::fs::read_to_string(output.path()).map_err(|_| "Expected a readable UTF-8 staged diff.")
}

fn require_staged_rules(root: &Path) -> Result<(), &'static str> {
    // Patch mode discovers document links on disk. Never let unstaged metadata
    // change which documents the staged patch appears to cover.
    let untracked = git_output(
        &["ls-files", "--others", "--", ".kimun.toml"],
        root,
        None,
        10,
    );
    if !untracked.ok() || !untracked.text.is_empty() {
        return Err("Review untracked .kimun.toml before checking the index.");
    }
    if !unchanged(
        root,
        &[
            ".kimun.toml",
            ":(icase,glob)**/*.md",
            ":(icase,glob)**/*.markdown",
        ],
    ) {
        return Err("Review unstaged Markdown or .kimun.toml edits before checking the index.");
    }
    Ok(())
}

fn unchanged(root: &Path, paths: &[&str]) -> bool {
    let mut args = vec!["git", "diff", "--quiet", "--no-ext-diff", "--"];
    args.extend_from_slice(paths);
    run(&args, root, 15).ok()
}
