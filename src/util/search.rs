//! git grep can report unreadable files even when other paths matched.
use super::{Capture, Output, command, feed};
use std::path::Path;

pub(crate) fn git_search(args: &[&str], root: &Path) -> Output {
    let mut git = command(&["git", "grep"], Some(root), false);
    git.args(args).envs([("LC_ALL", "C")]);
    feed(git, "git", None, 60, Capture::GitSearch)
}

pub(super) fn result(code: Option<i32>, out: String, err: String) -> (Option<i32>, String) {
    if read_error(&err) {
        (Some(2), String::new())
    } else {
        (code, out)
    }
}

fn read_error(err: &str) -> bool {
    let failures = [
        "error:",
        "fatal:",
        "warning: could not open directory",
        "warning: unable to access",
        "warning: could not open file",
        "warning: failed to read",
    ];
    err.lines()
        .any(|line| failures.iter().any(|prefix| line.starts_with(prefix)))
}

// Git diagnostics may quote paths with bytes outside UTF-8. Never lose the error prefix.
pub(super) fn diagnostics(mut src: std::process::ChildStderr) -> std::thread::JoinHandle<String> {
    use std::io::Read;
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        if src.read_to_end(&mut bytes).is_err() {
            return "error: incomplete Git diagnostics".to_owned();
        }
        String::from_utf8_lossy(&bytes).into_owned()
    })
}
