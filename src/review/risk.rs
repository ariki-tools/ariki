//! How risky a change is: size, spread, sensitive paths, changed dependencies, what kimün
//! sees, and the calls the change left behind.

use super::Tier;
use crate::checks::is_lockfile;
use crate::config::Review;
use crate::util::{git, parse_kv, run_data, which};
use std::path::Path;

#[derive(Debug)]
pub struct Risk {
    pub score: u32,
    pub tier: Tier,
    pub reasons: Vec<String>,
}

/// Points and the reason for them.
type Factor = (u32, String);

fn numstat(root: &Path, base: &str) -> (u32, Vec<String>) {
    let rows = git(&["diff", "--numstat", base], root);
    let parsed = rows.lines().filter_map(|row| {
        let mut cols = row.split('\t');
        let (added, deleted, path) = (cols.next()?, cols.next()?, cols.next()?);
        Some((
            added.parse::<u32>().unwrap_or(0) + deleted.parse::<u32>().unwrap_or(0),
            path.to_string(),
        ))
    });
    let (counts, files): (Vec<u32>, Vec<String>) = parsed.unzip();
    (counts.iter().sum(), files)
}

pub(super) fn is_sensitive(path: &str, markers: &[String]) -> bool {
    let low = path.to_lowercase();
    markers.iter().any(|m| low.contains(&m.to_lowercase()))
}

/// `points` when any changed file is `hit`, naming up to four of them.
fn flagged(files: &[String], points: u32, label: &str, hit: impl Fn(&str) -> bool) -> Factor {
    let found: Vec<&str> = files
        .iter()
        .map(String::as_str)
        .filter(|f| hit(f))
        .take(4)
        .collect();
    let points = if found.is_empty() { 0 } else { points };
    (points, format!("{label}: {}", found.join(", ")))
}

fn shape_factors(root: &Path, base: &str, markers: &[String]) -> Vec<Factor> {
    let (lines, files) = numstat(root, base);
    let spread = (files.len() as u32 * 3 / 2).min(15);
    vec![
        ((lines / 20).min(30), format!("{lines} lines changed")),
        (spread, format!("{} files", files.len())),
        flagged(&files, 25, "sensitive paths", |f| is_sensitive(f, markers)),
        flagged(&files, 10, "dependencies changed", is_lockfile),
    ]
}

fn km_short(root: &Path, args: &[&str]) -> Option<String> {
    let cmd: Vec<&str> = ["km"]
        .iter()
        .chain(args)
        .chain(&["--format", "short"])
        .copied()
        .collect();
    let out = run_data(&cmd, root, None, 120);
    (out.ok() && !out.text.is_empty()).then(|| out.last_line().to_string())
}

fn number(line: &str, key: &str) -> f64 {
    parse_kv(line)
        .get(key)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.0)
}

/// Callers left without tests, and the drop in score; their lines become context.
fn kimun_factors(root: &Path, base: &str, context: &mut Vec<String>) -> Vec<Factor> {
    if !which("km") {
        return vec![];
    }
    let mut factors = vec![];
    if let Some(impact) = km_short(root, &["impact", "--since-ref", base]) {
        let unprotected = number(&impact, "unprotected") as u32;
        factors.push((
            (unprotected * 3).min(15),
            format!("{unprotected} callers without tests"),
        ));
        context.push(impact);
    }
    if let Some(diff) = km_short(root, &["score", "diff", "--git-ref", base]) {
        let drop = -number(&diff, "delta");
        let points = if drop > 0.0 {
            ((drop * 5.0) as u32 + 1).min(15)
        } else {
            0
        };
        factors.push((points, format!("kimün score {:+.2}", -drop)));
        context.push(diff);
    }
    factors
}

pub(super) fn tier_for(score: u32, cfg: &Review) -> Tier {
    match score {
        s if s >= cfg.risk_deep => Tier::Panel,
        s if s >= cfg.risk_fast => Tier::Fast,
        _ => Tier::None,
    }
}

fn capped_diff(root: &Path, base: &str, limit: usize) -> String {
    let mut diff = git(&["diff", "--unified=3", base], root);
    if diff.len() > limit {
        diff.truncate(diff.floor_char_boundary(limit));
        diff.push_str(&format!("\n… diff truncated at {limit} chars"));
    }
    diff
}

/// (risk, diff text, static context) of the branch and working tree against base.
pub fn assess(root: &Path, base: &str, cfg: &Review, graph: bool) -> (Risk, String, String) {
    let mut context = vec![];
    let mut factors = shape_factors(root, base, &cfg.sensitive_paths);
    factors.extend(kimun_factors(root, base, &mut context));
    let reach = graph
        .then(|| super::reach::left_behind(root, base))
        .flatten();
    if let Some((points, why, calls)) = reach {
        factors.push((points, why));
        context.push(calls);
    }
    let score = factors.iter().map(|f| f.0).sum::<u32>().min(100);
    let reasons = factors
        .iter()
        .filter(|f| f.0 > 0)
        .map(|(p, why)| format!("{why} (+{p})"))
        .collect();
    let risk = Risk {
        score,
        tier: tier_for(score, cfg),
        reasons,
    };
    (
        risk,
        capped_diff(root, base, cfg.max_diff_chars),
        context.join("\n"),
    )
}

#[cfg(test)]
#[path = "risk_test.rs"]
mod tests;
