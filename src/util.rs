//! Helpers every module shares: processes with a timeout, git, and output caps.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Exit code and combined output of a process.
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
            text: text.trim().to_string(),
        },
        None => Output {
            code: 124,
            text: format!("{name}: timed out after {secs}s"),
        },
    }
}

/// Spawn, feed, collect, never panic: a missing program is exit 127, a timeout is exit 124,
/// as a shell would say.
fn execute(mut command: Command, name: &str, stdin: Option<&str>, secs: u64) -> Output {
    let Ok(mut child) = command.spawn() else {
        return Output {
            code: 127,
            text: format!("{name}: not found"),
        };
    };
    if let (Some(input), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let input = input.to_string();
        thread::spawn(move || pipe.write_all(input.as_bytes()));
    }
    let out = reader(child.stdout.take().expect("piped stdout"));
    let err = reader(child.stderr.take().expect("piped stderr"));
    let code = wait(&mut child, Duration::from_secs(secs));
    let text = format!(
        "{}{}",
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default()
    );
    finish(code, text, name, secs)
}

/// Run a command, feeding `stdin`.
pub fn run_with(cmd: &[&str], cwd: Option<&Path>, stdin: Option<&str>, secs: u64) -> Output {
    execute(command(cmd, cwd, stdin.is_some()), cmd[0], stdin, secs)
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

/// git output, or "" when git fails: callers treat both as "nothing there".
pub fn git(args: &[&str], cwd: &Path) -> String {
    let mut cmd = vec!["git"];
    cmd.extend_from_slice(args);
    let out = run(&cmd, cwd, 60);
    if out.ok() { out.text } else { String::new() }
}

pub fn repo_root(cwd: &Path) -> Option<PathBuf> {
    let out = git(&["rev-parse", "--show-toplevel"], cwd);
    (!out.is_empty()).then(|| PathBuf::from(out))
}

pub fn has_head(root: &Path) -> bool {
    !git(&["rev-parse", "--verify", "-q", "HEAD"], root).is_empty()
}

fn lines(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Files changed against HEAD, plus untracked ones, relative to the root.
pub fn changed_files(root: &Path) -> Vec<String> {
    let tracked = if has_head(root) {
        git(&["diff", "--name-only", "HEAD"], root)
    } else {
        git(&["diff", "--name-only", "--cached"], root)
    };
    let untracked = git(&["ls-files", "--others", "--exclude-standard"], root);
    let mut files = lines(&tracked);
    files.extend(lines(&untracked));
    files.sort();
    files.dedup();
    files
}

pub fn staged_files(root: &Path) -> Vec<String> {
    lines(&git(
        &["diff", "--cached", "--name-only", "--diff-filter=ACMR"],
        root,
    ))
}

/// The last `n` lines of a command's output: where errors usually are.
pub fn tail(text: &str, n: usize) -> String {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// Trim what goes back to a model: every token costs the user money.
pub fn cap(text: &str, max_lines: usize) -> String {
    let all: Vec<&str> = text.trim().lines().collect();
    let mut out: String = all
        .iter()
        .take(max_lines)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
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

pub fn data_dir() -> PathBuf {
    let dir = std::env::var_os("ARIKI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| home().join(".local/share"));
            base.join("ariki")
        });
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
