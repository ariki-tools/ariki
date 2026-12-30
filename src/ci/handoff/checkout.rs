//! Only the caller selects the comparison base. Never evaluate a revision from the input.
use super::{Evidence, Path, git_output, resolve_commit};
fn clean(root: &Path) -> bool {
    let args = [
        "--no-optional-locks",
        "-c",
        "core.fsmonitor=false",
        "-c",
        "core.quotePath=true",
        "status",
        "--porcelain",
        "--untracked-files=all",
        "--ignore-submodules=none",
    ];
    let status = git_output(&args, root, 30);
    status.ok() && status.text.is_empty()
}

fn revisions(root: &Path, base: &str) -> Option<(String, String)> {
    let head = resolve_commit(root, "HEAD").ok()?;
    let target = resolve_commit(root, base).ok()?;
    Some((head, target))
}

pub(super) fn compare(root: &Path, base: &str, report: &Evidence) -> Option<&'static str> {
    let pair = revisions(root, base)?;
    clean(root).then_some(())?;
    (pair == revisions(root, base)?).then_some(())?;
    let expected = (&report.head, &report.base);
    match (&pair.0, &pair.1) == expected {
        true => Some("match"),
        false => Some("stale"),
    }
}
