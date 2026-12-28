//! kimün (`km`) as a library of facts: function complexity, file scores, project score.

use super::Findings;
use crate::config::Config;
use crate::util::{git, read_json, run_data, state_dir, which};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;

pub(super) type Functions = HashMap<(String, String), u64>;

fn km_json(args: &[&str], cwd: &Path) -> Value {
    let cmd: Vec<&str> = ["km"].iter().chain(args).copied().collect();
    let out = run_data(&cmd, cwd, None, 120);
    let parsed = out
        .ok()
        .then(|| serde_json::from_str(&out.text).ok())
        .flatten();
    parsed.unwrap_or(Value::Null)
}

fn clean(path: &str) -> String {
    path.trim_start_matches("./").to_string()
}

fn entries(data: &Value, key: &str) -> Vec<Value> {
    let list = if key.is_empty() { data } else { &data[key] };
    list.as_array().cloned().unwrap_or_default()
}

/// (path, function) → cognitive complexity, from `km cogcom` JSON.
pub(super) fn functions_of(data: &Value) -> Functions {
    let mut out = HashMap::new();
    for entry in entries(data, "") {
        let path = clean(entry["path"].as_str().unwrap_or(""));
        for f in entries(&entry, "functions") {
            let name = f["name"].as_str().unwrap_or("").to_string();
            out.insert((path.clone(), name), f["complexity"].as_u64().unwrap_or(0));
        }
    }
    out
}

/// Tier 0: functions of one file above the cognitive complexity limit.
pub fn km_functions(root: &Path, file: &str, cfg: &Config) -> Findings {
    let mut res = Findings::default();
    if !which("km") || !root.join(file).is_file() {
        return res;
    }
    let limit = u64::from(cfg.gate.cognitive_max);
    let data = km_json(&["cogcom", file, "--format", "json"], root);
    let mut over: Vec<_> = functions_of(&data)
        .into_iter()
        .filter(|(_, cc)| *cc > limit)
        .collect();
    over.sort();
    for ((path, name), cc) in over {
        res.fail(format!(
            "{path} {name}: cognitive complexity {cc} > {limit}. Extract or flatten it."
        ));
    }
    res
}

/// Score of every file under a directory.
pub(super) fn file_scores(dir: &Path) -> HashMap<String, f64> {
    let target = dir.to_string_lossy();
    let data = km_json(
        &["score", &target, "--format", "json", "--bottom", "100000"],
        dir,
    );
    let score = |e: &Value| {
        (
            clean(e["path"].as_str().unwrap_or("")),
            e["score"].as_f64().unwrap_or(0.0),
        )
    };
    entries(&data, "needs_attention")
        .iter()
        .map(score)
        .collect()
}

/// Cognitive complexity of every function under a directory.
pub(super) fn functions(dir: &Path) -> Functions {
    let target = dir.to_string_lossy();
    functions_of(&km_json(
        &["cogcom", &target, "--format", "json", "--top", "100000"],
        dir,
    ))
}

fn cached_score(cache: &Path, head: &str) -> Option<(f64, String)> {
    let cached = read_json(cache);
    if cached["head"].as_str() != Some(head) {
        return None;
    }
    Some((
        cached["score"].as_f64()?,
        cached["grade"].as_str().unwrap_or("").into(),
    ))
}

/// Score and grade of the project at HEAD, cached per commit.
pub fn project_score(root: &Path) -> Option<(f64, String)> {
    let head = git(&["rev-parse", "HEAD"], root);
    let cache = state_dir(root).join("project-score.json");
    if let Some(hit) = cached_score(&cache, &head) {
        return Some(hit);
    }
    let data = km_json(&["score", "--format", "json", "--bottom", "1"], root);
    let score = data["score"].as_f64()?;
    let grade = data["grade"].as_str().unwrap_or("").to_string();
    let _ = std::fs::write(
        &cache,
        json!({"head": head, "score": score, "grade": grade}).to_string(),
    );
    Some((score, grade))
}

#[cfg(test)]
#[path = "kimun_test.rs"]
mod tests;
