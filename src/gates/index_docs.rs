//! Inputs for kimün patch mode. A partial working copy must not relax the index.
use crate::util::{git_output, run};
use std::collections::BTreeSet;
use std::path::Path;

const MARKDOWN: [&str; 2] = [":(icase,glob)**/*.md", ":(icase,glob)**/*.markdown"];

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

// In a merge, keep this commit's own paths, and every Markdown file so that a
// document updated on the other side still counts as updated.
fn scope(own: &BTreeSet<String>) -> Vec<String> {
    let own = own.iter().map(|path| format!(":(literal){path}"));
    own.chain(MARKDOWN.map(String::from)).collect()
}

pub(super) fn patch(root: &Path, own: Option<&BTreeSet<String>>) -> Result<String, &'static str> {
    require_staged_rules(root)?;
    if own.is_some_and(BTreeSet::is_empty) {
        return Ok(String::new());
    }
    let output = tempfile::NamedTempFile::new().map_err(|_| "Cannot create a temporary diff.")?;
    let path = output.path().to_str().ok_or("Invalid temporary path.")?;
    let destination = format!("--output={path}");
    let paths = own.map(scope).unwrap_or_default();
    let mut args = vec![
        "git",
        "diff",
        "--cached",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--unified=0",
        "--no-renames",
        &destination,
        "--",
    ];
    args.extend(paths.iter().map(String::as_str));
    let diff = run(&args, root, 30);
    if !diff.ok() {
        return Err("Could not read the staged diff.");
    }
    std::fs::read_to_string(output.path()).map_err(|_| "Expected a readable UTF-8 staged diff.")
}

fn require_staged_rules(root: &Path) -> Result<(), &'static str> {
    // Patch mode discovers document links on disk. Never let unstaged metadata
    // change which documents the staged patch appears to cover.
    let untracked = git_output(&["ls-files", "--others", "--", ".kimun.toml"], root, 10);
    if !untracked.ok() || !untracked.text.is_empty() {
        return Err("Review untracked .kimun.toml before checking the index.");
    }
    let [md, markdown] = MARKDOWN;
    if !unchanged(root, &[".kimun.toml", md, markdown]) {
        return Err("Review unstaged Markdown or .kimun.toml edits before checking the index.");
    }
    Ok(())
}

fn unchanged(root: &Path, paths: &[&str]) -> bool {
    let mut args = vec!["git", "diff", "--quiet", "--no-ext-diff", "--"];
    args.extend_from_slice(paths);
    run(&args, root, 15).ok()
}
