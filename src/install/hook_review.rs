//! Read-only checks before installing Git hooks or repairing agent settings.
use super::githooks::named;
pub(super) mod git;
use std::{
    io,
    path::{Path, PathBuf},
};
mod commands;
mod query;
mod read;
mod scripts;

pub(super) struct Directory {
    pub path: PathBuf,
    pub custom: bool,
}

pub(super) fn directory(root: &Path) -> io::Result<Directory> {
    let default = git::default_dir(root)?;
    let path = git::hooks(root, &default)?;
    Ok(Directory {
        custom: path != default,
        path,
    })
}

#[derive(Default)]
pub(crate) struct Audit {
    warnings: Vec<String>,
    notes: Vec<String>,
}

impl Audit {
    fn warn(&mut self, reason: impl Into<String>) {
        self.warnings.push(reason.into());
    }

    pub(crate) fn report(&self) -> bool {
        println!("Git hook review (static checks only)");
        for note in &self.notes {
            println!("  {note}");
        }
        for warning in &self.warnings {
            println!("  Review: {warning}");
        }
        !self.warnings.is_empty()
    }

    pub(super) fn require_reviewed(&self) -> io::Result<()> {
        if self.warnings.is_empty() {
            return Ok(());
        }
        Err(io::Error::other(
            "Git hook review required before installation. Run ariki doctor --hooks and inspect the reported settings in isolation.",
        ))
    }

    fn configured(&mut self, data: &str) {
        let commands: Vec<_> = named::pairs(data)
            .filter(|(key, _)| key.ends_with(".command"))
            .collect();
        self.notes
            .push(format!("{} configured Git hook commands", commands.len()));
        if named::conflict(data) {
            self.warnings
                .push("modified, duplicate or incomplete Ariki Git hook settings".into());
        }
        if commands.into_iter().any(|(_, cmd)| scripts::transfer(cmd)) {
            self.warnings
                .push("a configured Git hook command references a download tool".into());
        }
    }
}

pub(crate) fn inspect(root: &Path) -> io::Result<Audit> {
    let mut audit = Audit::default();
    audit.configured(&named::entries(root)?);
    if commands::present(root)? {
        audit.warn("repository Git settings can run external commands (fsmonitor, SSH, filters or diff drivers)");
    }
    let dir = directory(root)?;
    if dir.custom {
        audit
            .notes
            .push("Git uses a custom hooks directory. Verify its owner and contents.".into());
    }
    scripts::check(&dir.path, &mut audit);
    project_automation(root, &mut audit);
    Ok(audit)
}

pub(super) fn before_install(root: &Path, git_hooks: bool) -> io::Result<()> {
    if git_hooks {
        inspect(root)?.require_reviewed()?;
    }
    Ok(())
}

pub(crate) fn needs_review(root: &Path) -> bool {
    !inspect(root).is_ok_and(|audit| audit.warnings.is_empty())
}

pub(crate) const NOTICE: &str = "Ariki paused automatic session tasks. Session changes are unverified. Ask the user to review Git hooks with ariki doctor --hooks in isolation before continuing. Do not run or repair those hooks automatically.";

pub(crate) fn report(root: &Path) -> bool {
    match inspect(root) {
        Ok(audit) => audit.report(),
        Err(_) => {
            println!("Git hook review incomplete. Check Git configuration and file permissions.");
            true
        }
    }
}

fn project_automation(root: &Path, audit: &mut Audit) {
    for name in [".githooks", ".husky", ".vscode/tasks.json"] {
        if root.join(name).symlink_metadata().is_ok() {
            audit.notes.push(format!(
                "{name} present. Review before enabling project automation."
            ));
        }
    }
}
