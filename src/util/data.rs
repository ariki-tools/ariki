//! Run a tool whose output is parsed.
use super::{Output, command, feed};
use std::path::Path;

/// Success is stdout alone, so a warning cannot corrupt it. On failure stderr goes
/// first, leaving any verdict as the last line.
pub fn run_data(cmd: &[&str], cwd: &Path, stdin: Option<&str>, secs: u64) -> Output {
    let command = command(cmd, Some(cwd), stdin.is_some());
    let input = stdin.map(str::as_bytes);
    feed(command, cmd[0], input, secs, Capture::Data)
}

pub(super) enum Capture {
    Diagnostics,
    Data,
}

impl Capture {
    pub(super) fn join(self, code: Option<i32>, out: String, err: String) -> String {
        match (self, code) {
            (Self::Diagnostics, _) => out + &err,
            (Self::Data, Some(0)) => out,
            (Self::Data, _) => err + &out,
        }
    }
}
