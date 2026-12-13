//! Named git hooks (git ≥ 2.54) in a versioned `.ariki/hooks.gitconfig`, included from
//! `.git/config`, so they run next to lefthook, husky, just or anything else.

use crate::util::git;
use std::io;
use std::path::Path;

pub(super) const HOOKS: [(&str, &str); 3] = [
    ("pre-commit", "ariki-stage"),
    ("commit-msg", "ariki-commit-msg"),
    ("pre-push", "ariki-push"),
];
pub(super) const INCLUDE: &str = "../.ariki/hooks.gitconfig";

const GIT_HOOK_SCRIPT: &str = r#"#!/bin/sh
# Managed by `ariki init`. Called by the named git hooks in .ariki/hooks.gitconfig.
event="$1"; shift
if ! command -v ariki >/dev/null 2>&1; then
  echo "ariki not installed: skipping $event (CI still checks). https://ariki.tools" >&2
  exit 0
fi
exec ariki git "$event" "$@"
"#;

fn git_version() -> (u32, u32) {
    let out = git(&["--version"], Path::new("."));
    let mut nums = out
        .split(|c: char| !c.is_ascii_digit())
        .filter_map(|s| s.parse().ok());
    (nums.next().unwrap_or(0), nums.next().unwrap_or(0))
}

fn write_exec(path: &Path, text: &str) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::write(path, text)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
}

pub(super) fn gitconfig() -> String {
    let header = "# Managed by `ariki init`. Named git hooks (git >= 2.54): they run alongside any\n\
                  # other hook manager. Enable with: git config include.path ../.ariki/hooks.gitconfig\n";
    let hooks = HOOKS.iter().map(|(event, name)| {
        format!("[hook \"{name}\"]\n\tevent = {event}\n\tcommand = sh .ariki/git-hook {event}\n")
    });
    std::iter::once(header.to_string()).chain(hooks).collect()
}

fn legacy_script(event: &str) -> String {
    format!(
        "#!/bin/sh\n# managed by ariki\ncommand -v ariki >/dev/null 2>&1 || exit 0\nexec ariki git {event} \"$@\"\n"
    )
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

/// Older git: classic hook files, only where no other tool lives.
fn legacy(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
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

fn include(root: &Path) -> &'static str {
    let included = git(&["config", "--local", "--get-all", "include.path"], root);
    if included.lines().any(|l| l == INCLUDE) {
        return "git: named hooks already included";
    }
    git(
        &["config", "--local", "--add", "include.path", INCLUDE],
        root,
    );
    "git: included .ariki/hooks.gitconfig (named hooks)"
}

pub(super) fn install(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let dir = root.join(".ariki");
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join("hooks.gitconfig"), gitconfig())?;
    write_exec(&dir.join("git-hook"), GIT_HOOK_SCRIPT)?;
    log.push("wrote .ariki/hooks.gitconfig and .ariki/git-hook".into());
    if git_version() < (2, 54) {
        return legacy(root, log);
    }
    log.push(include(root).into());
    Ok(())
}

#[cfg(test)]
#[path = "githooks_test.rs"]
mod tests;
