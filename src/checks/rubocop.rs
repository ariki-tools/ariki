//! Match repeated diagnostics one for one. Moving unchanged code is fine,
//! fixing one violation cannot pay for a different one.
mod matching;
mod references;
mod runner;
mod scope;
mod signature;

use super::Findings;
use matching::delta;
use runner::scan;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
struct Report {
    files: Vec<File>,
    summary: Summary,
}

#[derive(Deserialize)]
struct Summary {
    target_file_count: usize,
    inspected_file_count: usize,
    offense_count: usize,
}

#[derive(Deserialize)]
struct File {
    path: String,
    offenses: Vec<Offense>,
}

#[derive(Deserialize)]
struct Offense {
    cop_name: String,
    severity: String,
    message: String,
    location: Location,
}

#[derive(Deserialize)]
struct Location {
    start_line: usize,
    start_column: usize,
}

struct Key {
    owner: String,
    line: usize,
    rule: String,
    severity: String,
    message: String,
    column: usize,
    code: Vec<u8>,
}

type Issues = Vec<Key>;

fn excluded(report: &Report, status: i32) -> bool {
    let counts = &report.summary;
    status == 0
        && report.files.is_empty()
        && counts.target_file_count == 0
        && counts.inspected_file_count == 0
        && counts.offense_count == 0
}

fn checked_file(report: Report, file: &str, status: i32) -> Result<File, &'static str> {
    let counts = report.summary;
    let [entry]: [File; 1] = report
        .files
        .try_into()
        .map_err(|_| "Expected one inspected file.")?;
    let exact = counts.target_file_count == 1
        && counts.inspected_file_count == 1
        && entry.path == file
        && entry.offenses.len() == counts.offense_count;
    if !exact || (status == 1 && entry.offenses.is_empty()) {
        return Err("Inconsistent RuboCop report.");
    }
    Ok(entry)
}

fn parse(json: &str, file: &str, text: &[u8], status: i32) -> Result<Issues, &'static str> {
    let report: Report = serde_json::from_str(json).map_err(|_| "Invalid RuboCop JSON.")?;
    if excluded(&report, status) {
        return Err("RuboCop excluded the requested file. Review the lint scope.");
    }
    let entry = checked_file(report, file, status)?;
    let lines: Vec<_> = text.split(|b| *b == b'\n').collect();
    entry
        .offenses
        .into_iter()
        .map(|issue| issue.key(&lines))
        .collect()
}

impl Offense {
    fn key(self, lines: &[&[u8]]) -> Result<Key, &'static str> {
        let line = self.location.start_line;
        let code = lines
            .get(line.wrapping_sub(1))
            .ok_or("Invalid RuboCop line.")?;
        let code = signature::anchor(&self.cop_name, code, lines);
        Ok(Key {
            owner: String::new(),
            line,
            rule: self.cop_name,
            severity: self.severity,
            message: self.message,
            column: self.location.start_column,
            code: code.to_vec(),
        })
    }
}

pub(super) fn compare(
    root: &Path,
    file: &str,
    text: &[u8],
    deadline: std::time::Instant,
    previous: impl FnOnce() -> Result<Option<Vec<u8>>, &'static str>,
) -> Result<Findings, &'static str> {
    let current = scan(root, file, text, deadline)?;
    if current.is_empty() {
        return Ok(Findings::default());
    }
    let old = previous()?
        .map(|s| scan(root, file, &s, deadline))
        .transpose()?
        .unwrap_or_default();
    Ok(delta(file, current, old))
}

#[cfg(test)]
#[path = "rubocop_test.rs"]
mod tests;
