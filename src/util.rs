//! Helpers every module shares: processes with a timeout, git, and output caps.

mod git;
pub(crate) use git::hash_objects;
pub use git::{changed_files, git, git_output, git_with, has_head, repo_root, staged_files};

use std::collections::HashMap;

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Exit code and captured output of a process.
pub struct Output {
    pub code: i32,
    pub text: String,
}

impl Output {
    pub fn ok(&self) -> bool {
        self.code == 0
    }

    /// The last non-empty line: km's `--format short` answers in one line.
    pub fn last_line(&self) -> &str {
        self.text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
    }
}

pub(crate) fn reader<R: Read + Send + 'static>(mut src: R) -> thread::JoinHandle<String> {
    thread::spawn(move || {
        let mut buf = String::new();
        let _ = src.read_to_string(&mut buf);
        buf
    })
}

pub(crate) fn wait(child: &mut std::process::Child, timeout: Duration) -> Option<i32> {
    let start = Instant::now();
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status.code().unwrap_or(1));
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        thread::sleep(Duration::from_millis(5));
    }
}

pub(crate) fn command(cmd: &[&str], cwd: Option<&Path>, stdin: bool) -> Command {
    let mut command = Command::new(cmd[0]);
    command
        .args(&cmd[1..])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(if stdin { Stdio::piped() } else { Stdio::null() });
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    command
}

fn finish(code: Option<i32>, text: String, name: &str, secs: u64) -> Output {
    match code {
        Some(code) => Output {
            code,
            // NUL-delimited Git records can start with whitespace that belongs to the path.
            text: if text.ends_with('\0') {
                text
            } else {
                text.trim().to_string()
            },
        },
        None => Output {
            code: 124,
            text: format!("{name}: timed out after {secs}s"),
        },
    }
}

/// Spawn, feed, collect, never panic: a missing program is exit 127, a timeout is exit 124,
/// as a shell would say.
pub(crate) fn execute(command: Command, name: &str, stdin: Option<&[u8]>, secs: u64) -> Output {
    feed(command, name, stdin, secs, |_, out, err| out + &err)
}

/// Run a tool whose output is parsed. Success is stdout alone, so a warning cannot
/// corrupt it. On failure stderr goes first, leaving any verdict as the last line.
pub fn run_data(cmd: &[&str], cwd: &Path, stdin: Option<&str>, secs: u64) -> Output {
    let command = command(cmd, Some(cwd), stdin.is_some());
    feed(
        command,
        cmd[0],
        stdin.map(str::as_bytes),
        secs,
        |code, out, err| match code {
            Some(0) => out,
            _ => err + &out,
        },
    )
}

fn feed(
    mut command: Command,
    name: &str,
    stdin: Option<&[u8]>,
    secs: u64,
    join: fn(Option<i32>, String, String) -> String,
) -> Output {
    let Ok(mut child) = command.spawn() else {
        return Output {
            code: 127,
            text: format!("{name}: not found"),
        };
    };
    if let (Some(input), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let input = input.to_vec();
        thread::spawn(move || pipe.write_all(&input));
    }
    collect(child, name, secs, join)
}

fn collect(
    mut child: std::process::Child,
    name: &str,
    secs: u64,
    join: fn(Option<i32>, String, String) -> String,
) -> Output {
    let out = reader(child.stdout.take().expect("piped stdout"));
    let err = child.stderr.take().map(reader);
    let code = wait(&mut child, Duration::from_secs(secs));
    let out = out.join().unwrap_or_default();
    let err = err.and_then(|reader| reader.join().ok());
    finish(code, join(code, out, err.unwrap_or_default()), name, secs)
}

/// Run a command, feeding `stdin`.
pub fn run_with(cmd: &[&str], cwd: Option<&Path>, stdin: Option<&str>, secs: u64) -> Output {
    execute(
        command(cmd, cwd, stdin.is_some()),
        cmd[0],
        stdin.map(str::as_bytes),
        secs,
    )
}

/// What git exports to its hooks. A project command (tests, lint, CI steps) must find its
/// repository from its own directory: a test suite that creates repositories would otherwise
/// write into the user's, as `GIT_DIR` is absolute when git runs a hook from a worktree.
pub const GIT_HOOK_ENV: [&str; 8] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_COMMON_DIR",
    "GIT_PREFIX",
    "GIT_QUARANTINE_PATH",
];

pub(crate) fn project_command(cmd: &str, cwd: &Path) -> Command {
    let mut command = command(&["sh", "-c", cmd], Some(cwd), false);
    for var in GIT_HOOK_ENV {
        command.env_remove(var);
    }
    command
}

/// A project's own command (`just test`, a CI step), outside git's hook environment.
pub fn run_project(cmd: &str, cwd: &Path, secs: u64) -> Output {
    execute(project_command(cmd, cwd), "sh", None, secs)
}

pub fn run(cmd: &[&str], cwd: &Path, secs: u64) -> Output {
    run_with(cmd, Some(cwd), None, secs)
}

/// The last `n` lines of a command's output: where errors usually are.
pub fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Trim what goes back to a model: every token costs the user money.
pub fn cap(text: &str, max_lines: usize) -> String {
    let all: Vec<&str> = text.trim().lines().collect();
    let mut out = all[..all.len().min(max_lines)].join("\n");
    out.truncate(out.floor_char_boundary(4000));
    if all.len() > max_lines {
        let hidden = all.len() - max_lines;
        out.push_str(&format!(
            "\n… {hidden} more lines (run the check yourself for the full list)"
        ));
    }
    out
}

/// Per-repository state, inside .git so it is never committed.
pub fn state_dir(root: &Path) -> PathBuf {
    let git_dir = git(&["rev-parse", "--absolute-git-dir"], root);
    let dir = if git_dir.is_empty() {
        root.join(".ariki-state")
    } else {
        PathBuf::from(git_dir).join("ariki")
    };
    let _ = std::fs::create_dir_all(&dir);
    dir
}

/// Start `ariki <args>` detached in `cwd`, so a hook or the status line never waits on it.
pub fn spawn_background(args: &[&str], cwd: &Path) {
    use std::os::unix::process::CommandExt;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = Command::new(exe)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
}

pub(crate) fn data_path() -> PathBuf {
    std::env::var_os("ARIKI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home().join(".local/share"));
            base.join("ariki")
        })
}

pub fn data_dir() -> PathBuf {
    let dir = data_path();
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

pub fn which(name: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| dir.join(name).is_file())
}

/// Parse km's `--format short` lines: `word key:value key:value`.
pub fn parse_kv(line: &str) -> HashMap<String, String> {
    line.split_whitespace()
        .filter_map(|tok| tok.split_once(':'))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

pub fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}

pub fn read_json(path: &Path) -> serde_json::Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

#[cfg(test)]
#[path = "util_test.rs"]
mod tests;
