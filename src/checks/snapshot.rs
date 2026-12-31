//! Tier 1: measure the touched files as a source has them (the stage, the working tree)
//! against HEAD, in temporary directories, so untouched code can never fail the gate.

use super::Findings;
use super::kimun::{Functions, file_scores, functions, project_score};
use crate::config::Config;
use crate::util::{has_head, which};
use std::collections::HashMap;
use std::path::Path;

mod merged;

/// Where the files of a snapshot come from.
#[derive(Clone, Copy)]
pub enum Source<'a> {
    Index,
    Worktree,
    Rev(&'a str),
}

pub(super) fn content(root: &Path, file: &str, source: Source) -> Option<Vec<u8>> {
    let spec = match source {
        Source::Worktree => return std::fs::read(root.join(file)).ok(),
        Source::Index => format!(":{file}"),
        Source::Rev(rev) => format!("{rev}:{file}"),
    };
    let out = std::process::Command::new("git")
        .args(["show", &spec])
        .current_dir(root)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

fn save(target: &Path, bytes: Vec<u8>) -> bool {
    let dir_ready = target
        .parent()
        .is_some_and(|p| std::fs::create_dir_all(p).is_ok());
    dir_ready && std::fs::write(target, bytes).is_ok()
}

/// Write the files as `source` has them under `dest`, at the same paths; how many were.
pub fn write_files(root: &Path, files: &[String], source: Source, dest: &Path) -> usize {
    let saved = files
        .iter()
        .filter_map(|f| content(root, f, source).map(|bytes| save(&dest.join(f), bytes)));
    saved.filter(|ok| *ok).count()
}

/// The files and the project's kimün config, as `source` has them, under `dest`.
fn materialize(root: &Path, files: &[String], source: Source, dest: &Path) -> usize {
    let kimun = root.join(".kimun.toml");
    if kimun.is_file() {
        let _ = std::fs::copy(kimun, dest.join(".kimun.toml"));
    }
    write_files(root, files, source, dest)
}

pub(super) struct Measure {
    pub new_scores: HashMap<String, f64>,
    pub old_scores: HashMap<String, f64>,
    pub new_fns: Functions,
    pub old_fns: Functions,
}

fn measure(root: &Path, files: &[String], source: Source) -> Option<Measure> {
    let tmp = tempfile::Builder::new().prefix("ariki-").tempdir().ok()?;
    let (new_dir, old_dir) = (tmp.path().join("new"), tmp.path().join("old"));
    std::fs::create_dir_all(&new_dir).ok()?;
    std::fs::create_dir_all(&old_dir).ok()?;
    if materialize(root, files, source, &new_dir) == 0 {
        return None;
    }
    if has_head(root) {
        materialize(root, files, Source::Rev("HEAD"), &old_dir);
    }
    let mut measured = Measure {
        new_scores: file_scores(&new_dir),
        old_scores: file_scores(&old_dir),
        new_fns: functions(&new_dir),
        old_fns: functions(&old_dir),
    };
    if matches!(source, Source::Index) {
        merged::add(&mut measured, root, files, tmp.path())?;
    }
    Some(measured)
}

/// Err fails the gate, Ok is a note, None says nothing.
type Judgement = Option<Result<String, String>>;

pub(super) fn judge_file(
    path: &str,
    score: f64,
    before: Option<f64>,
    floor: f64,
    tol: f64,
) -> Judgement {
    let Some(before) = before else {
        let low = score < floor - tol;
        return low.then(|| {
            Err(format!(
                "{path}: new file scores {score:.1}, below the project's {floor:.1}"
            ))
        });
    };
    if score < before - tol && score < floor {
        return Some(Err(format!(
            "{path}: {before:.1} → {score:.1}, worse and below the project's {floor:.1}"
        )));
    }
    ((score - before).abs() >= 0.1).then(|| Ok(format!("{path}: {before:.1} → {score:.1}")))
}

fn judge_files(res: &mut Findings, m: &Measure, floor: f64, tol: f64) {
    let mut paths: Vec<_> = m.new_scores.iter().collect();
    paths.sort_by(|a, b| a.0.cmp(b.0));
    let judged = paths
        .into_iter()
        .filter_map(|(p, &s)| judge_file(p, s, m.old_scores.get(p).copied(), floor, tol));
    for judgement in judged {
        match judgement {
            Err(problem) => res.fail(problem),
            Ok(note) => res.note(note),
        }
    }
}

pub(super) fn judge_functions(res: &mut Findings, m: &Measure, limit: u64) {
    let mut over: Vec<_> = m.new_fns.iter().filter(|&(_, &cc)| cc > limit).collect();
    over.sort();
    for ((path, name), &cc) in over {
        let was = m.old_fns.get(&(path.clone(), name.clone())).copied();
        if was.is_some_and(|w| cc <= w) {
            continue;
        }
        let what = was.map_or("new function".to_string(), |w| format!("was {w}"));
        res.fail(format!("{path} {name}: cognitive complexity {cc} > {limit} ({what}). Extract helpers or flatten the nesting."));
    }
}

/// Tier 1: the touched files as `source` has them, against HEAD, file by file.
///
/// A file fails when it got worse and ends below the project score; a new file fails when
/// it starts below it. A function fails when it crosses the cognitive limit or grows while
/// above it. Untouched files and deletions can never fail this gate.
pub fn snapshot_gate(root: &Path, files: &[String], source: Source, cfg: &Config) -> Findings {
    let mut res = Findings::default();
    if !which("km") {
        res.note("km not installed: kimün gate skipped (brew install lnds/kimun/kimun)".into());
        return res;
    }
    let Some(m) = measure(root, files, source) else {
        return res;
    };
    let floor = has_head(root)
        .then(|| project_score(root))
        .flatten()
        .map_or(0.0, |s| s.0);
    judge_files(&mut res, &m, floor, cfg.gate.commit_tolerance);
    judge_functions(&mut res, &m, u64::from(cfg.gate.cognitive_max));
    res
}

#[cfg(test)]
#[path = "snapshot_test.rs"]
mod tests;
