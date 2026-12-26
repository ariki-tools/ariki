//! Match only the same run in the same thread. Never retain entries or free-form output.
use super::notification::{Start, id, is_completion, start};
use super::{INCOMPLETE, INVALID, Value};
use std::collections::HashMap;

#[derive(Default)]
pub(super) struct Pairs {
    thread: Option<String>,
    runs: HashMap<String, Option<Start>>,
}

impl Pairs {
    pub(super) fn completed(&mut self, message: &Value) -> Result<bool, String> {
        let params = &message["params"];
        let thread = id(&params["threadId"])?;
        let run = &params["run"];
        if self.thread.get_or_insert_with(|| thread.to_owned()) != thread {
            return Err(INVALID.into());
        }
        let key = id(&run["id"])?;
        if is_completion(message, run)? {
            self.end(key, start(params)?)
        } else {
            self.begin(key, start(params)?)
        }
    }

    fn begin(&mut self, key: &str, value: Start) -> Result<bool, String> {
        if self.runs.len() >= 256 || self.runs.contains_key(key) {
            return Err("Duplicate start or capture exceeds 256 runs. Start a new capture.".into());
        }
        self.runs.insert(key.to_owned(), Some(value));
        Ok(false)
    }

    fn end(&mut self, key: &str, value: Start) -> Result<bool, String> {
        if self.runs.get_mut(key).and_then(Option::take) != Some(value) {
            return Err("Unmatched Codex hook completion. Start a new capture.".into());
        }
        Ok(true)
    }

    pub(super) fn finish(self) -> Result<usize, String> {
        if self.runs.is_empty() || self.runs.values().any(Option::is_some) {
            return Err(INCOMPLETE.into());
        }
        Ok(self.runs.len())
    }
}

#[cfg(test)]
#[path = "pairs_test.rs"]
mod tests;
