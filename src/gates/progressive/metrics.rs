//! Compare tracked sources by path. Renames start without inherited allowances.
use super::{coverage::Changes, measure};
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

type Names = BTreeMap<String, Vec<u64>>;
type Functions = BTreeMap<String, Names>;

impl File {
    fn record(self, values: &mut Functions) {
        let names = values.entry(self.path).or_default();
        for function in self.functions {
            names
                .entry(function.name)
                .or_default()
                .push(function.complexity);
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

fn complexity(
    old: Functions,
    current: Functions,
    limit: u64,
    changes: &Changes,
) -> Result<(), String> {
    changes.require("complexity", &old, &current)?;
    let empty = Names::new();
    for (file, names) in current {
        let previous = old.get(&file).unwrap_or(&empty);
        check_file(&file, previous, names, limit)?;
    }
    Ok(())
}

fn check_file(file: &str, previous: &Names, names: Names, limit: u64) -> Result<(), String> {
    for (name, scores) in names {
        let prior = previous.get(&name).map(Vec::as_slice).unwrap_or_default();
        if allowed(prior, &scores, limit) {
            continue;
        }
        return Err(format!(
            "{file} {name}: complexity {scores:?}, base {prior:?}, target {limit}. Changed namesakes must meet the target."
        ));
    }
    Ok(())
}

pub(super) fn compare(
    old: Option<&Path>,
    new: &Path,
    g: &Gate,
    changes: &Changes,
) -> Result<(), String> {
    if g.progressive_complexity {
        let previous = old.map(functions).transpose()?.unwrap_or_default();
        complexity(
            previous,
            functions(new)?,
            u64::from(g.cognitive_max),
            changes,
        )?;
    }
    if let Some(min) = g.progressive_maintainability_min {
        super::maintainability::check(old, new, min, changes)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "metrics_test.rs"]
mod tests;
