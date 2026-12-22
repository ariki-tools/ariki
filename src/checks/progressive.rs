//! Compare each file under one policy. Only the source comes from Git, never an
//! executable or a linter configuration from an older revision.
use super::{Findings, Source, rubocop};
use crate::config::Config;
use crate::util::git_output;
use std::collections::BTreeSet;
use std::path::Path;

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
) -> Findings {
    if !enabled(cfg) || skip.contains("rubocop") {
        return super::tools(root, files, skip, &cfg.checks);
    }
    let mut rest = skip.clone();
    rest.insert("rubocop");
    let mut res = super::tools(root, files, &rest, &cfg.checks);
    for file in files.iter().filter(|name| ruby_file(root, name, source)) {
        compare(&mut res, root, file, source, "HEAD");
    }
    res
}

pub(crate) fn committed(res: &mut Findings, root: &Path, cfg: &Config, base: &str) {
    if !enabled(cfg) {
        return;
    }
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
        return;
    }
    for file in diff.text.split_terminator('\0') {
        compare(res, root, file, Source::Rev("HEAD"), base);
    }
}

fn read(root: &Path, file: &str, source: Source) -> Option<String> {
    let bytes = super::snapshot::content(root, file, source)?;
    String::from_utf8(bytes).ok()
}

fn compare(res: &mut Findings, root: &Path, file: &str, source: Source, base: &str) {
    let Some(text) = read(root, file, source) else {
        res.fail(format!("[rubocop] Cannot read {file} as UTF-8."));
        return;
    };
    let previous = || read(root, file, Source::Rev(base));
    match rubocop::compare(root, file, &text, previous) {
        Ok(report) => res.extend(report),
        Err(reason) => res.fail(format!("[rubocop] {file}: {reason}")),
    }
}
