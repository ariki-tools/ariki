//! `ariki init` wires a repository; `ariki doctor` says what is there. Nothing is clobbered:
//! existing handlers keep their order when missing commands are appended.

mod doctor;
mod exposure;
mod githooks;
pub(crate) mod hook_review;
mod scaffold;
mod stack_lines;
pub mod sync;
mod tasks;
mod template;

pub use doctor::doctor;
pub use hook_review::approval::manage_commands;

pub use crate::project::detect_test_command;

use crate::adapters::Agent;
use crate::util::now;
use crate::wiring::{self, load_json, write_json};
use serde_json::json;
use std::io;
use std::path::Path;

pub fn init(root: &Path, agents: &[Agent], ci: bool) -> io::Result<Vec<String>> {
    configure(root, agents, ci, true)
}

/// Keep agent integration independent of the repository's Git hook manager.
pub fn configure(
    root: &Path,
    agents: &[Agent],
    ci: bool,
    git_hooks: bool,
) -> io::Result<Vec<String>> {
    let mut log = vec![];
    hook_review::before_install(root, git_hooks)?;
    wiring::preflight(agents, root)?;
    let policy = wiring::attribution::preflight(root, agents)?;
    scaffold::config(root, &mut log)?;
    if git_hooks {
        githooks::install(root, &mut log)?;
    } else {
        log.push("Git hooks left unchanged, including previously installed Ariki hooks.".into());
    }
    for agent in agents {
        log.push(wiring::install(*agent, root)?);
    }
    scaffold::context(root, &mut log)?;
    log.extend(wiring::attribution::instructions(root, agents, policy)?);
    if ci {
        scaffold::ci(root, &mut log)?;
    }
    Ok(log)
}

pub(crate) fn shell_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The status line command to set, given the one already there: the user's own keeps
/// showing (`--with`), also across reinstalls, unless `replace`.
pub(crate) fn statusline_command(exe: &str, previous: Option<&str>, replace: bool) -> String {
    let ours = format!("{exe} statusline");
    let previous = previous
        .map(str::trim)
        .filter(|p| !p.is_empty() && !replace);
    let Some(previous) = previous else {
        return ours;
    };
    match previous.split_once("ariki statusline") {
        Some((_, rest)) => format!("{ours}{rest}"),
        None => format!("{ours} --with {}", shell_quote(previous)),
    }
}

/// Point Claude Code's status line at ariki, keeping a backup of the settings.
pub fn install_statusline(settings: &Path, replace: bool) -> io::Result<String> {
    let mut data = load_json(settings);
    if settings.exists() {
        std::fs::copy(
            settings,
            settings.with_extension(format!("json.bak-{}", now() as u64)),
        )?;
    }
    let previous = data["statusLine"]["command"].as_str().map(String::from);
    let exe = std::env::current_exe().map_or("ariki".into(), |p| p.display().to_string());
    let command = statusline_command(&exe, previous.as_deref(), replace);
    let note = if command.contains(" --with ") {
        " (your own status line stays on top; --replace drops it)"
    } else {
        ""
    };
    data["statusLine"] = json!({"type": "command", "command": command, "padding": 0});
    write_json(settings, &data)?;
    Ok(format!("status line set in {}{note}", settings.display()))
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
