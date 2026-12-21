//! Classic Git hooks belong in private Git metadata, never in shared hook managers.
use super::{HOOKS, Path, io};
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use tempfile::NamedTempFile;

fn create(dir: &Path, event: &str) -> io::Result<&'static str> {
    let mut file = NamedTempFile::new_in(dir)?;
    writeln!(
        file,
        "#!/bin/sh\n# managed by ariki\ncommand -v ariki >/dev/null 2>&1 || exit 0\nexec ariki git {event} \"$@\""
    )?;
    file.as_file()
        .set_permissions(std::fs::Permissions::from_mode(0o755))?;
    match file.persist_noclobber(dir.join(event)) {
        Ok(_) => Ok("installed"),
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
            Ok("already exists, left unchanged")
        }
        Err(e) => Err(e.error),
    }
}

pub(super) fn install(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let dir = super::super::hook_review::directory(root)?;
    if dir.custom || !super::super::hook_review::git::unlinked(&dir.path) {
        return Err(io::Error::other(
            "Existing Git hooks directory left unchanged. Review it and use Git 2.54+ for named hooks.",
        ));
    }
    std::fs::create_dir_all(&dir.path)?;
    for (event, _) in HOOKS {
        let state = create(&dir.path, event)?;
        log.push(format!("git: {event} {state}"));
    }
    Ok(())
}
