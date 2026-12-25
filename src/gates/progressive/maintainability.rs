//! Hold each file to the lower of its measured baseline and the configured MI goal.
use super::measure;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Deserialize)]
pub(super) struct Maintainability {
    path: String,
    mi_score: f64,
}

fn maintainability(root: &Path) -> Result<BTreeMap<String, f64>, String> {
    let files: Vec<Maintainability> = measure(root, &["miv"])?;
    let mut values = BTreeMap::new();
    for file in files {
        if !file.mi_score.is_finite() || values.insert(file.path, file.mi_score).is_some() {
            return Err("Invalid or duplicate maintainability measurement.".into());
        }
    }
    Ok(values)
}

pub(super) fn check(
    old: Option<&Path>,
    new: &Path,
    min: f64,
    changes: &super::coverage::Changes,
) -> Result<(), String> {
    let previous = old.map(maintainability).transpose()?.unwrap_or_default();
    let current = maintainability(new)?;
    changes.require("maintainability", &previous, &current)?;
    for (path, value) in current {
        let floor = previous.get(&path).copied().unwrap_or(min).min(min);
        if value >= floor {
            continue;
        }
        return Err(format!(
            "{path}: maintainability {value:.4} below {floor:.4}, target {min}."
        ));
    }
    Ok(())
}
