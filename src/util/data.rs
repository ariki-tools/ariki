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
    GitSearch,
    Diagnostics,
    Data,
}

impl Capture {
    pub(super) fn output(
        self,
        code: Option<i32>,
        out: String,
        err: String,
        name: &str,
        secs: u64,
    ) -> Output {
        let (code, text) = match (self, code) {
            (Self::GitSearch, _) => super::search::result(code, out, err),
            (Self::Data, Some(0)) => (code, out),
            (Self::Diagnostics, _) => (code, out + &err),
            (Self::Data, _) => (code, err + &out),
        };
        super::finish(code, text, name, secs)
    }
}
