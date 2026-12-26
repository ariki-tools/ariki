//! Follow a dedicated JSONL feed. Never launch a client or read session history.
use super::{Path, Value, input, summarize};
use std::io::{BufRead, Read, Write};
mod notification;
mod pairs;
use pairs::Pairs;

const LIMIT: u64 = 256 * 1024;
const INVALID: &str =
    "Invalid Codex hook stream. Use one checkout, one thread and a fresh inventory.";
const INCOMPLETE: &str = "Incomplete Codex hook capture. No pairs or missing completions.";
const OUTPUT: &str = "Could not write the diagnostic.";

fn next(reader: &mut impl BufRead) -> Result<Option<Value>, String> {
    let mut line = Vec::new();
    let size = reader
        .take(LIMIT + 1)
        .read_until(b'\n', &mut line)
        .map_err(|_| INVALID)?;
    if size == 0 {
        return Ok(None);
    }
    input::decode(line.as_slice()).map(Some)
}

fn emit(output: &mut impl Write, line: &str) -> Result<(), String> {
    writeln!(output, "{line}")
        .and_then(|_| output.flush())
        .map_err(|_| OUTPUT.into())
}

pub fn follow(root: &Path, mut reader: impl BufRead, mut output: impl Write) -> Result<(), String> {
    let inventory = next(&mut reader)?.ok_or(INVALID)?;
    let hooks = input::validate(&inventory, root)?;
    let mut pairs = Pairs::default();
    while let Some(message) = next(&mut reader)? {
        if pairs.completed(&message)? {
            let line = summarize(&message, hooks)?;
            emit(
                &mut output,
                &format!("Paired · {line} · identity unverified"),
            )?;
        }
    }
    let count = pairs.finish()?;
    emit(
        &mut output,
        &format!("Capture ended: {count} paired. Enforcement unknown."),
    )
}

#[cfg(test)]
#[path = "stream_test.rs"]
mod tests;
