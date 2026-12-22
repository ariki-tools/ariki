//! Named git hooks (git ≥ 2.54) written straight into the repository's own `.git/config`.
//!
//! Never through a versioned file: a config `include.path` applies whatever the file says,
//! so any branch could set `core.fsmonitor`, `core.sshCommand` or a new hook and run code on
//! the next `git status`. The hook command is an inline one-liner for the same reason: no
//! script from the working tree runs. Earlier installs (`.ariki/hooks.gitconfig` and its
//! include) are migrated away.

use crate::util::{git, git_output};
mod classic;
pub(super) mod named;
use std::io;
use std::path::Path;

pub(super) const HOOKS: [(&str, &str); 4] = [
    ("pre-commit", "ariki-stage"),
    ("commit-msg", "ariki-commit-msg"),
    ("pre-push", "ariki-push"),
    ("post-commit", "ariki-index"),
];

/// What versions before 0.3 installed: a versioned config, included from `.git/config`.
const LEGACY_INCLUDE: &str = "../.ariki/hooks.gitconfig";
const LEGACY_FILES: [&str; 2] = [".ariki/hooks.gitconfig", ".ariki/git-hook"];
const LEGACY_MARK: &str = "Managed by `ariki init`";

/// The hook: ariki when installed, a note otherwise (CI still checks). Git appends the hook's
/// arguments, which the function passes on.
pub(super) fn command(event: &str) -> String {
    format!(
        "ariki_hook() {{ command -v ariki >/dev/null 2>&1 || {{ echo 'ariki not installed: {event} skipped (CI still checks). https://ariki.tools' >&2; exit 0; }}; exec ariki git {event} \"$@\"; }}; ariki_hook"
    )
}

fn git_version() -> (u32, u32) {
    let out = git(&["--version"], Path::new("."));
    let mut nums = out
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|s| s.parse().ok());
    (nums.next().unwrap_or(0), nums.next().unwrap_or(0))
}

fn drop_include(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let included = git(&["config", "--local", "--get-all", "include.path"], root);
    if included.lines().any(|l| l == LEGACY_INCLUDE) {
        let argv = [
            "config",
            "--local",
            "--fixed-value",
            "--unset-all",
            "include.path",
            LEGACY_INCLUDE,
        ];
        if !git_output(&argv, root, 10).ok() {
            return Err(io::Error::other("Cannot remove the legacy Git include"));
        }
        log.push("git: removed the include of .ariki/hooks.gitconfig (a versioned config can run code on checkout)".into());
    }
    Ok(())
}

fn legacy_file(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|meta| meta.is_file() && meta.len() <= 262144)
        && std::fs::read_to_string(path).is_ok_and(|text| text.contains(LEGACY_MARK))
}

/// Never follow a link while cleaning up the pre-0.3 files.
fn migrate(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    drop_include(root, log)?;
    if root.join(".ariki").is_symlink() {
        return Ok(());
    }
    let stale: Vec<_> = LEGACY_FILES
        .into_iter()
        .filter(|f| legacy_file(&root.join(f)))
        .collect();
    for file in &stale {
        std::fs::remove_file(root.join(file))?;
    }
    let _ = std::fs::remove_dir(root.join(".ariki"));
    if !stale.is_empty() {
        log.push(format!("removed {}: commit the deletion", stale.join(", ")));
    }
    Ok(())
}

pub(super) fn install(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    migrate(root, log)?;
    if git_version() < (2, 54) {
        return classic::install(root, log);
    }
    named::install(root)?;
    log.push(
        "git: named hooks ariki-stage, ariki-commit-msg, ariki-push, ariki-index in .git/config"
            .into(),
    );
    Ok(())
}

pub(super) fn installed(root: &Path) -> bool {
    named::intact(root)
}

#[cfg(test)]
#[path = "githooks_test.rs"]
mod tests;
