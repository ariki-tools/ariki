//! Approve only the reviewed repository Git settings. Script findings remain independent.
use super::{Audit, commands, store};
use std::{
    io::{self, IsTerminal},
    path::Path,
};

pub(super) fn check(root: &Path, audit: &mut Audit) -> io::Result<()> {
    let id = match commands::settings(root)? {
        commands::Settings::None => return Ok(()),
        commands::Settings::ReviewOnly => {
            audit.warn("repository Git settings can run external commands. Complex commands and paths require review every time.");
            return Ok(());
        }
        commands::Settings::Eligible(id) => id,
    };
    if store::approved(root, &id).unwrap_or(false) {
        audit
            .notes
            .push("Local Git commands match your approval for this checkout.".into());
    } else {
        audit.warn(format!("repository Git settings can run external commands. Inspect them privately before using ariki doctor --hooks --approve-commands {}",&id[..16]));
    }
    Ok(())
}

fn confirm() -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stderr().is_terminal() {
        return Err(io::Error::other(
            "Approval requires an interactive terminal",
        ));
    }
    eprintln!(
        "Only continue if you reviewed all local and worktree Git commands, including includes. Type approve to trust these settings in this checkout."
    );
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if answer.trim() != "approve" {
        return Err(io::Error::other("Approval cancelled"));
    }
    Ok(())
}

fn approve(root: &Path, token: &str, ask: impl FnOnce() -> io::Result<()>) -> io::Result<()> {
    let changed = || {
        io::Error::other(
            "Git settings changed or the review ID is invalid. Run ariki doctor --hooks again.",
        )
    };
    let id = commands::fingerprint(root)?.ok_or_else(changed)?;
    if token != &id[..16] {
        return Err(changed());
    }
    ask()?;
    if commands::fingerprint(root)?.as_ref() != Some(&id) {
        return Err(changed());
    }
    store::save(root, &id)
}

pub fn manage_commands(root: &Path, token: Option<&str>) -> Result<u8, String> {
    match token {
        Some(id) => approve(root, id, confirm),
        None => store::forget(root),
    }
    .map_err(|e| e.to_string())?;
    println!(
        "Updated local Git command approval. Run ariki doctor --hooks to check for other warnings."
    );
    Ok(0)
}

#[cfg(test)]
#[path = "approval_test.rs"]
mod tests;
