//! Compare tracked sources by path. Renames start without inherited allowances.
use super::measure;
use crate::config::Gate;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
struct File {
    path: String,
    functions: Vec<Function>,
}

#[derive(Deserialize)]
struct Function {
    name: String,
    complexity: u64,
}

type Functions = BTreeMap<(String, String), Vec<u64>>;

impl File {
    fn record(self, values: &mut Functions) {
        for function in self.functions {
            let key = (self.path.clone(), function.name);
            values.entry(key).or_default().push(function.complexity);
        }
    }
}

fn functions(root: &Path) -> Result<Functions, String> {
    let mut values = Functions::new();
    let files: Vec<File> = measure(root, &["cogcom"])?;
    for file in files {
        file.record(&mut values);
    }
    Ok(values)
}

// Namesakes have no stable scope in the report. Do not transfer a high budget between them.
fn allowed(prior: &[u64], current: &[u64], limit: u64) -> bool {
    if prior == current || current.iter().all(|&v| v <= limit) {
        return true;
    }
    matches!((prior, current), ([before], [after]) if after <= before)
}

fn complexity(old: Functions, current: Functions, limit: u64) -> Result<(), String> {
    for (key, scores) in current {
        let prior = old.get(&key).map(Vec::as_slice).unwrap_or_default();
        if allowed(prior, &scores, limit) {
            continue;
        }
        let (file, name) = key;
        return Err(format!(
            "{file} {name}: complexity {scores:?}, base {prior:?}, target {limit}. Changed namesakes must meet the target."
        ));
    }
    Ok(())
}

pub(super) fn compare(old: Option<&Path>, new: &Path, g: &Gate) -> Result<(), String> {
    if g.progressive_complexity {
        let previous = old.map(functions).transpose()?.unwrap_or_default();
        complexity(previous, functions(new)?, u64::from(g.cognitive_max))?;
    }
    if let Some(min) = g.progressive_maintainability_min {
        super::maintainability::check(old, new, min)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "metrics_test.rs"]
mod tests;
