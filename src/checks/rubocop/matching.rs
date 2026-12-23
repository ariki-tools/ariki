//! RuboCop includes measurements and source line references in diagnostic text.
//! Match by location within the code, independent of shifts above it.
use super::signature::{Signature, signature};
use super::{Findings, Issues};
use std::collections::HashMap;

fn budget(old: &Issues) -> HashMap<Signature<'_>, Vec<f64>> {
    let mut counts = HashMap::new();
    for key in old {
        if matches!(key.severity.as_str(), "fatal" | "error") || key.rule == "Lint/Syntax" {
            continue;
        }
        let (id, value) = signature(key);
        counts.entry(id).or_insert_with(Vec::new).push(value);
    }
    counts
}

fn consume(values: &mut Vec<f64>, value: f64) -> bool {
    let best = values
        .iter()
        .enumerate()
        .filter(|(_, n)| **n >= value)
        .min_by(|a, b| a.1.total_cmp(b.1));
    let Some((index, _)) = best else { return false };
    values.swap_remove(index);
    true
}

pub(super) fn delta(file: &str, current: Issues, old: Issues) -> Findings {
    let mut counts = budget(&old);
    let mut res = Findings::default();
    let total = current.len();
    for key in &current {
        let (id, value) = signature(key);
        if !counts.get_mut(&id).is_some_and(|v| consume(v, value)) {
            res.fail(format!(
                "[rubocop] {file}:{}:{}: {}: {}",
                key.line, key.column, key.rule, key.message
            ));
        }
    }
    let inherited = total - res.problems.len();
    if inherited > 0 {
        res.note(format!("[rubocop] {file}: {inherited} inherited findings."));
    }
    res
}
