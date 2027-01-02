//! Which processes work inside a folder: a shell, an agent or a server whose current directory
//! would vanish with the worktree.

#[cfg(not(target_os = "macos"))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(not(target_os = "macos"))]
use linux::running;
#[cfg(target_os = "macos")]
use macos::running;

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Process {
    pub pid: u32,
    pub name: String,
    pub cwd: PathBuf,
}

/// Every process whose folder can be read, or None when the answer cannot be trusted: a
/// listing that does not place this very process where it is may be wrong about the others.
pub(super) fn processes() -> Option<Vec<Process>> {
    let here = std::env::current_dir().ok()?.canonicalize().ok()?;
    #[cfg(not(target_os = "macos"))]
    let all = running()?;
    #[cfg(target_os = "macos")]
    let all = running();
    all.iter()
        .any(|p| p.pid == std::process::id() && p.cwd == here)
        .then_some(all)
}

/// Why the processes stop a folder from going, or None when nobody works in it.
pub(super) fn reason(path: &Path, processes: Option<&[Process]>) -> Option<String> {
    let Some(processes) = processes else {
        return Some("could not check whether a process uses it".into());
    };
    let real = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let user = processes.iter().find(|p| p.cwd.starts_with(&real))?;
    Some(format!("in use by {} (pid {})", user.name, user.pid))
}

#[cfg(test)]
#[path = "in_use_test.rs"]
mod tests;
