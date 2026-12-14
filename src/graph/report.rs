//! The graph's answers as lines for a person or an agent.

use super::altered::Kind;
use super::impact::{COMMON, Effect};
use super::scan::Caller;

/// More callers than this, and the list is a command to list them.
pub const MANY: usize = 25;

pub fn caller_line(c: &Caller) -> String {
    match (&c.within, c.line) {
        (_, 0) if c.calls.is_empty() => c.file.clone(),
        (_, 0) => format!("{} ({})", c.file, c.calls.join(", ")),
        (Some(f), line) => format!("{}:{line} in {f}", c.file),
        (None, line) => format!("{}:{line}", c.file),
    }
}

fn calls(n: usize) -> String {
    match n {
        1 => "1 call".to_string(),
        n => format!("{n} calls"),
    }
}

fn headline(e: &Effect) -> String {
    let (name, at, n) = (&e.name, &e.at, calls(e.callers.len()));
    let what = match e.kind {
        Kind::Removed => format!("`{name}` was removed ({at})"),
        Kind::Signature => format!("`{name}` changed its signature ({at})"),
    };
    let tail = match (e.common, e.kind) {
        (true, _) => format!("; more than {COMMON} files name it, too many to follow:"),
        (_, Kind::Removed) => format!(", yet {n} remain:"),
        _ => format!("; {n} the change did not touch:"),
    };
    what + &tail
}

fn sites(e: &Effect, max: usize) -> Vec<String> {
    if e.common || e.callers.len() > MANY {
        return vec![format!("  list them with `ariki graph callers {}`", e.name)];
    }
    let shown = e.callers.iter().take(max);
    let mut out: Vec<String> = shown.map(|c| format!("  {}", caller_line(c))).collect();
    if e.callers.len() > max {
        out.push(format!("  … {} more", e.callers.len() - max));
    }
    out
}

/// One headline per effect, then up to `max` call sites each.
pub fn describe(effects: &[Effect], max: usize) -> Vec<String> {
    let each = effects.iter().map(|e| (headline(e), sites(e, max)));
    each.flat_map(|(h, s)| std::iter::once(h).chain(s))
        .collect()
}

#[cfg(test)]
#[path = "report_test.rs"]
mod tests;
