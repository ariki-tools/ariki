//! Derive the checkout state from one Git snapshot. Keep paths out of the advice.
use ariki::util::git_output;
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum State {
    Outside,
    Empty,
    Clean,
    Working,
    Staged,
    Mixed,
    Conflict,
}

pub(super) struct Snapshot {
    pub state: State,
    pub tracked_diff: bool,
}

pub(super) fn inspect(root: &Path) -> Result<Snapshot, String> {
    let args = [
        "--no-optional-locks",
        "-c",
        "core.fsmonitor=false",
        "status",
        "--porcelain=v2",
        "--branch",
        "--no-ahead-behind",
        "--untracked-files=normal",
        "--ignore-submodules=none",
    ];
    let output = git_output(&args, root, 30);
    if !output.ok() {
        return Err("Cannot inspect this project. Run git status to diagnose the problem.".into());
    }
    parse(&output.text)
}

const INVALID: &str = "Unexpected Git status. Run git status to review your changes.";

#[derive(Default)]
struct Changes {
    staged: bool,
    modified: bool,
    untracked: bool,
    conflict: bool,
}

impl Changes {
    fn record(&mut self, line: &str) -> Result<(), String> {
        match line.as_bytes() {
            [b'1' | b'2', b' ', x, y, ..] => {
                self.staged |= *x != b'.';
                self.modified |= *y != b'.';
            }
            [b'?', b' ', ..] => self.untracked = true,
            [b'u', b' ', ..] => self.conflict = true,
            [b'#', b' ', ..] => (),
            _ => return Err(INVALID.into()),
        }
        Ok(())
    }

    fn state(&self, committed: bool) -> State {
        if self.conflict {
            return State::Conflict;
        }
        match (self.staged, self.modified || self.untracked, committed) {
            (true, true, _) => State::Mixed,
            (true, false, _) => State::Staged,
            (false, true, _) => State::Working,
            (false, false, true) => State::Clean,
            (false, false, false) => State::Empty,
        }
    }
}

fn parse(text: &str) -> Result<Snapshot, String> {
    let head = text
        .lines()
        .find_map(|line| line.strip_prefix("# branch.oid "))
        .ok_or(INVALID)?;
    let committed = head != "(initial)";
    let mut changes = Changes::default();
    for line in text.lines() {
        changes.record(line)?;
    }
    Ok(Snapshot {
        state: changes.state(committed),
        tracked_diff: committed && !changes.untracked && (changes.staged || changes.modified),
    })
}
