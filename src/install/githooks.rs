//! Named git hooks (git ≥ 2.54) written straight into the repository's own `.git/config`.
//!
//! Never through a versioned file: a config `include.path` applies whatever the file says,
//! so any branch could set `core.fsmonitor`, `core.sshCommand` or a new hook and run code on
//! the next `git status`. The hook command is an inline one-liner for the same reason: no
//! script from the working tree runs. Earlier installs (`.ariki/hooks.gitconfig` and its
//! include) are migrated away.

use crate::util::{git, run};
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

fn set_local(root: &Path, key: &str, value: &str) {
    git(&["config", "--local", "--replace-all", key, value], root);
}

fn write_hooks(root: &Path) {
    for (event, name) in HOOKS {
        set_local(root, &format!("hook.{name}.event"), event);
        set_local(root, &format!("hook.{name}.command"), &command(event));
    }
}

/// Drop the include of the versioned config and the files ariki itself wrote there.
fn migrate(root: &Path, log: &mut Vec<String>) {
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
        git(&argv, root);
        log.push("git: removed the include of .ariki/hooks.gitconfig (a versioned config can run code on checkout)".into());
    }
    let ours =
        |f: &str| std::fs::read_to_string(root.join(f)).is_ok_and(|t| t.contains(LEGACY_MARK));
    let stale: Vec<&str> = LEGACY_FILES.into_iter().filter(|f| ours(f)).collect();
    for file in &stale {
        let _ = std::fs::remove_file(root.join(file));
    }
    let _ = std::fs::remove_dir(root.join(".ariki"));
    if !stale.is_empty() {
        log.push(format!("removed {}: commit the deletion", stale.join(", ")));
    }
}

fn hooks_dir(root: &Path) -> std::path::PathBuf {
    let configured = git(&["config", "core.hooksPath"], root);
    let rel = if configured.is_empty() {
        git(&["rev-parse", "--git-path", "hooks"], root)
    } else {
        configured
    };
    root.join(rel)
}

fn write_exec(path: &Path, text: &str) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, text)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

fn legacy_script(event: &str) -> String {
    format!(
        "#!/bin/sh\n# managed by ariki\ncommand -v ariki >/dev/null 2>&1 || exit 0\nexec ariki git {event} \"$@\"\n"
    )
}

/// Older git: classic hook files, only where no other tool lives.
fn classic(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let dir = hooks_dir(root);
    std::fs::create_dir_all(&dir)?;
    for (event, _) in HOOKS {
        let target = dir.join(event);
        if std::fs::read_to_string(&target).is_ok_and(|t| !t.contains("ariki")) {
            log.push(format!(
                "git: {} exists; add to it: ariki git {event} \"$@\"",
                target.display()
            ));
            continue;
        }
        write_exec(&target, &legacy_script(event))?;
        log.push(format!("git: wrote {}", target.display()));
    }
    Ok(())
}

pub(super) fn install(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    migrate(root, log);
    if git_version() < (2, 54) {
        return classic(root, log);
    }
    write_hooks(root);
    log.push(
        "git: named hooks ariki-stage, ariki-commit-msg, ariki-push, ariki-index in .git/config"
            .into(),
    );
    Ok(())
}

/// Whether this repository's own config has ariki's hooks.
pub(super) fn installed(root: &Path) -> bool {
    run(
        &[
            "git",
            "config",
            "--local",
            "--get",
            "hook.ariki-stage.command",
        ],
        root,
        10,
    )
    .ok()
}

#[cfg(test)]
#[path = "githooks_test.rs"]
mod tests;
