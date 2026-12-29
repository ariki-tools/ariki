//! One local pool per account. Never derive a second pool from a project or client profile.
use super::{
    Queue,
    policy::Policy,
    storage::{self, Store},
};
mod account;
mod config;
mod initialize;
mod paths;

use account::home;
use config::{defaults, read};
use paths::{absent, outside_git, validate};
use std::path::Path;
use std::time::Duration;

type Result<T> = std::result::Result<T, &'static str>;
const UNSAFE: &str = "Use the account home outside checkouts with trusted, unlinked directories.";
const INVALID: &str = "Check the private resources.toml file and its [resources.tests] table.";
const STATE: &str = "Cannot open the test queue. Check its integrity before retrying.";
const ROOT: &str = ".ariki-resources";
pub fn open() -> Result<Queue> {
    open_at(&home()?, &std::env::current_dir().map_err(|_| UNSAFE)?)
}

pub fn policy() -> Result<Policy> {
    policy_at(&home()?, &std::env::current_dir().map_err(|_| UNSAFE)?)
}

pub(super) fn open_at(home: &Path, cwd: &Path) -> Result<Queue> {
    validate(home, cwd)?;
    let root = home.join(ROOT);
    initialize::ensure(home, &root, cwd)?;
    let store = Store::new(&root, cwd).map_err(|_| UNSAFE)?;
    if !outside_git(&root) {
        return Err(UNSAFE);
    }
    store.open(Duration::from_secs(2)).map_err(|_| STATE)
}

pub(super) fn policy_at(home: &Path, cwd: &Path) -> Result<Policy> {
    let checkout = validate(home, cwd)?;
    let mut dir = home.to_owned();
    for name in [".config", "ariki"] {
        dir.push(name);
        if absent(&dir)? {
            return defaults();
        }
        paths::trusted(&dir, &checkout)?;
    }
    let path = dir.join("resources.toml");
    if absent(&path)? {
        return defaults();
    }
    read(&path)
}

#[cfg(test)]
#[path = "personal_test.rs"]
mod tests;
