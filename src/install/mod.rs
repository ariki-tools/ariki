//! `ariki init` wires a repository; `ariki doctor` says what is there. Nothing is clobbered:
//! only entries that already belong to ariki are replaced.

mod doctor;
mod githooks;
mod scaffold;

pub use doctor::doctor;
pub use scaffold::detect_test_command;

use crate::adapters::Agent;
use crate::util::now;
use crate::wiring::{self, load_json, write_json};
use serde_json::json;
use std::io;
use std::path::Path;

pub fn init(root: &Path, agents: &[Agent], ci: bool) -> io::Result<Vec<String>> {
    let mut log = vec![];
    scaffold::config(root, &mut log)?;
    githooks::install(root, &mut log)?;
    for agent in agents {
        log.push(wiring::install(*agent, root)?);
    }
    scaffold::context(root, &mut log)?;
    if ci {
        scaffold::ci(root, &mut log)?;
    }
    Ok(log)
}

/// Point Claude Code's status line at ariki, keeping a backup of the settings.
pub fn install_statusline(settings: &Path) -> io::Result<String> {
    let mut data = load_json(settings);
    if settings.exists() {
        std::fs::copy(
            settings,
            settings.with_extension(format!("json.bak-{}", now() as u64)),
        )?;
    }
    let previous = data["statusLine"]["command"]
        .as_str()
        .map(|p| format!(" (was: {p})"));
    let exe = std::env::current_exe().map_or("ariki".into(), |p| p.display().to_string());
    data["statusLine"] =
        json!({"type": "command", "command": format!("{exe} statusline"), "padding": 0});
    write_json(settings, &data)?;
    Ok(format!(
        "status line set in {}{}",
        settings.display(),
        previous.unwrap_or_default()
    ))
}
