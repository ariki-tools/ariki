//! A user opts in once per machine. Repository files never select packages or commands.
mod brew;

mod process;

use crate::util::{home, spawn_background};
mod options;
use clap::ValueEnum;
pub use options::Options;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    #[default]
    Off,
    Daily,
    Session,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Tool {
    Ariki,
    Kimun,
    Gitleaks,
    AstGrep,
    Just,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    mode: Mode,
    #[serde(default = "default_tools")]
    tools: Vec<Tool>,
}

fn default_tools() -> Vec<Tool> {
    vec![Tool::Ariki, Tool::Kimun]
}

const POLICY: &str = "updates.toml";
const RESULT: &str = "last-update";

fn directory() -> io::Result<PathBuf> {
    let base = home();
    if !base.is_absolute() {
        return Err(io::Error::other(
            "Set an absolute HOME for personal settings",
        ));
    }
    Ok(base.join(".config/ariki"))
}

fn atomic(dir: &Path, name: &str, text: &str) -> io::Result<()> {
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(text.as_bytes())?;
    file.persist(dir.join(name))?;
    Ok(())
}

fn read(dir: &Path) -> io::Result<Policy> {
    match fs::read_to_string(dir.join(POLICY)) {
        Ok(text) => toml::from_str(&text).map_err(io::Error::other),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Policy::default()),
        Err(err) => Err(err),
    }
}

fn save(dir: &Path, policy: &Policy) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let text = toml::to_string(policy).map_err(io::Error::other)?;
    atomic(dir, POLICY, &text)
}

fn due(mode: Mode, dir: &Path) -> bool {
    match mode {
        Mode::Off => false,
        Mode::Session => true,
        Mode::Daily => fs::metadata(dir.join(RESULT))
            .and_then(|m| m.modified())
            .ok()
            .map(|time| time.elapsed().unwrap_or_default())
            .is_none_or(|age| age >= Duration::from_secs(86400)),
    }
}

pub(crate) fn schedule() {
    let Ok(dir) = directory() else { return };
    if read(&dir).is_ok_and(|policy| due(policy.mode, &dir)) && brew::bin_dir().is_ok() {
        spawn_background(&["updates", "--due"], &dir);
    }
}

fn update(dir: &Path, upgrade: impl FnOnce(&[Tool]) -> io::Result<()>) -> io::Result<()> {
    let lock = File::options()
        .create(true)
        .append(true)
        .open(dir.join("update.lock"))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(()),
        Err(std::fs::TryLockError::Error(error)) => return Err(error),
    }
    let result = run_locked(dir, upgrade);
    // A concurrent fork can retain the descriptor until exec.
    lock.unlock()?;
    result
}

fn run_locked(dir: &Path, upgrade: impl FnOnce(&[Tool]) -> io::Result<()>) -> io::Result<()> {
    let policy = read(dir)?;
    if !due(policy.mode, dir) {
        return Ok(());
    }
    let result = upgrade(&policy.tools);
    let message = match &result {
        Ok(()) => "completed".to_string(),
        Err(e) => format!("failed ({e})"),
    };
    atomic(dir, RESULT, &message)?;
    result
}

/// Keep Homebrew profiles valid when the Cellar version changes.
pub(crate) fn executable() -> io::Result<PathBuf> {
    brew::bin_dir()
        .map(|dir| dir.join("ariki"))
        .or_else(|_| std::env::current_exe())
}

#[cfg(test)]
#[path = "mod_test.rs"]
mod tests;
