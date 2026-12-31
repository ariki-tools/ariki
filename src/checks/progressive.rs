//! Compare each file under one policy. Only the source comes from Git, never an
//! executable or a linter configuration from an older revision.
mod batch;
use super::{Findings, Source, rubocop, snapshot::content};
use crate::config::Config;
use crate::util::git_output;
use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

fn enabled(cfg: &Config) -> bool {
    cfg.checks.linters && !cfg.gate.progressive_lint.is_empty()
}

fn ruby_file(root: &Path, file: &str, source: Source) -> bool {
    let removed = matches!(source, Source::Worktree) && !root.join(file).exists();
    !removed && file.ends_with(".rb")
}

pub(crate) fn change_tools(
    root: &Path,
    files: &[String],
    source: Source,
    skip: &BTreeSet<&str>,
    cfg: &Config,
    deadline: Instant,
) -> Findings {
    if !enabled(cfg) || skip.contains("rubocop") {
        return super::tools(root, files, skip, &cfg.checks);
    }
    let mut rest = skip.clone();
    rest.insert("rubocop");
    let mut res = super::tools(root, files, &rest, &cfg.checks);
    let files = files
        .iter()
        .map(String::as_str)
        .filter(|name| ruby_file(root, name, source));
    check(&mut res, root, files, source, "HEAD", deadline);
    res
}

pub(crate) fn committed(res: &mut Findings, root: &Path, cfg: &Config, base: &str) -> bool {
    if !enabled(cfg) {
        return false;
    }
    let ancestor = git_output(&["merge-base", "--all", base, "HEAD"], root, 60);
    if !ancestor.ok() || ancestor.text.lines().count() != 1 {
        res.fail("[rubocop] Cannot resolve a common Git base.".into());
        return true;
    }
    committed_files(res, root, &ancestor.text)
}

fn committed_files(res: &mut Findings, root: &Path, base: &str) -> bool {
    let diff = git_output(
        &[
            "diff",
            "--no-renames",
            "--name-only",
            "-z",
            "--diff-filter=AMT",
            base,
            "HEAD",
            "--",
            "*.rb",
        ],
        root,
        60,
    );
    if !diff.ok() {
        res.fail("[rubocop] Cannot list changed Ruby files.".into());
        return true;
    }
    if diff.text.is_empty() {
        return false;
    }
    check(
        res,
        root,
        diff.text.split_terminator('\0'),
        Source::Rev("HEAD"),
        base,
        Instant::now() + Duration::from_secs(600),
    );
    true
}

fn check<'a>(
    res: &mut Findings,
    root: &Path,
    files: impl Iterator<Item = &'a str>,
    source: Source,
    base: &str,
    deadline: Instant,
) {
    let names: Vec<_> = files.collect();
    batch::check(res, &names, deadline, |file| {
        let text = content(root, file, source).ok_or("Cannot read source.")?;
        let previous = || previous_source(root, base, file);
        rubocop::compare(root, file, &text, deadline, previous)
    });
}

fn previous_source(root: &Path, base: &str, file: &str) -> Result<Option<Vec<u8>>, &'static str> {
    let listing = git_output(
        &["--literal-pathspecs", "ls-tree", "-z", base, "--", file],
        root,
        30,
    );
    if !listing.ok() {
        return Err("Cannot inspect the lint baseline.");
    }
    if listing.text.is_empty() {
        return Ok(None);
    }
    content(root, file, Source::Rev(base))
        .map(Some)
        .ok_or("Cannot read the lint baseline.")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_missing_revision_is_not_a_new_file() {
        let dir = tempfile::tempdir().unwrap();
        assert!(super::previous_source(dir.path(), "missing", "new.rb").is_err());
    }
}
