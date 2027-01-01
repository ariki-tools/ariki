//! Functions and calls, as ast-grep sees them: each definition with its signature, each call
//! with the name it calls.

use super::hit::{Found, read};
use super::rules::{rules, supported};
use crate::util::run;
use std::path::Path;

/// A function: where it is and its signature, the text before its body.
#[derive(Debug, Clone, PartialEq)]
pub struct Def {
    pub name: String,
    pub file: String,
    pub start: usize,
    pub end: usize,
    pub signature: String,
}

/// A call of `name` on `line` of `file`.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub name: String,
    pub file: String,
    pub line: usize,
}

/// A call site and the function it sits in.
#[derive(Debug, Clone, PartialEq)]
pub struct Caller {
    pub file: String,
    /// 0 when only the file is known (kimün names callers by file).
    pub line: usize,
    pub within: Option<String>,
    /// The calls that reach the function, when kimün tells them (`prices.tax`).
    pub calls: Vec<String>,
}

#[derive(Default, Debug)]
pub struct Scan {
    pub defs: Vec<Def>,
    pub calls: Vec<Call>,
}

impl Scan {
    pub(super) fn add(&mut self, found: Found) {
        match found {
            Found::Def(d) => self.defs.push(d),
            Found::Call(c) => self.calls.push(c),
        }
    }

    /// The innermost function around `line` of `file`.
    pub fn within(&self, file: &str, line: usize) -> Option<&str> {
        let around = self.defs.iter().filter(|d| d.file == file);
        let around = around.filter(|d| (d.start..=d.end).contains(&line));
        let inner = around.min_by_key(|d| d.end - d.start)?;
        Some(&inner.name)
    }

    fn caller(&self, c: &Call) -> Caller {
        let within = self.within(&c.file, c.line).map(str::to_string);
        Caller {
            file: c.file.clone(),
            line: c.line,
            within,
            calls: vec![],
        }
    }

    /// Every call of `name`, with the function each one sits in.
    pub fn callers(&self, name: &str) -> Vec<Caller> {
        let calls = self.calls.iter().filter(|c| c.name == name);
        calls.map(|c| self.caller(c)).collect()
    }
}

/// Functions and calls in `files` (relative to `dir`) that the rules can read.
pub fn scan(dir: &Path, files: &[String]) -> Scan {
    let readable = files
        .iter()
        .filter(|f| supported(f) && dir.join(f).is_file());
    let readable: Vec<&str> = readable.map(String::as_str).collect();
    let (mut found, rules) = (Scan::default(), rules());
    for chunk in readable.chunks(400) {
        let mut argv = vec![
            "ast-grep",
            "scan",
            "--json=stream",
            "--inline-rules",
            &rules,
        ];
        argv.extend(chunk);
        let out = run(&argv, dir, 30).text;
        out.lines().filter_map(read).for_each(|f| found.add(f));
    }
    found
}

#[cfg(test)]
#[path = "scan_test.rs"]
mod tests;
