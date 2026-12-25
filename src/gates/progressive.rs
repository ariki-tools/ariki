//! Opt-in comparisons for push and CI. Kimün still enforces the configured trend checks.
use super::duplication::baseline::committed;
use crate::config::Gate;
use crate::util::{command, execute, git_output};
use serde::de::DeserializeOwned;
use std::path::Path;

mod coverage;
mod maintainability;
mod metrics;
mod scores;

fn measure<T: DeserializeOwned>(root: &Path, args: &[&str]) -> Result<T, String> {
    let mut cmd = vec!["km"];
    cmd.extend_from_slice(args);
    cmd.extend(["--format", "json"]);
    // Only stdout carries the report. A successful empty project emits a note on stderr.
    let mut process = command(&cmd, Some(root), false);
    process.stderr(std::process::Stdio::null());
    let out = execute(process, "km", None, 300);
    if !out.ok() {
        return Err(format!(
            "Measurement or trend check failed (exit {}). Run km {} --format short",
            out.code,
            args.join(" ")
        ));
    }
    serde_json::from_str(&out.text).map_err(|_| format!("Invalid km {} report.", args[0]))
}

pub(super) fn score(
    res: &mut crate::checks::Findings,
    root: &Path,
    base: &str,
    args: &[String],
    target: &str,
) {
    match trend(root, base, args, target) {
        Ok(note) => res.note(note),
        Err(reason) => res.fail(format!("[km score] {reason}")),
    }
}

fn trend(root: &Path, base: &str, args: &[String], target: &str) -> Result<String, String> {
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let report: scores::Trend = measure(root, &args)?;
    let head = crate::ci::resolve_commit(root, "HEAD")?;
    report.judge(base, &head, target)
}

pub(super) fn check_files(res: &mut crate::checks::Findings, root: &Path, base: &str, g: &Gate) {
    if g.progressive_health()
        && let Err(reason) = files(root, base, g)
    {
        res.fail(format!("[km health] {reason}"));
    }
}

fn files(root: &Path, base: &str, g: &Gate) -> Result<(), String> {
    let status = git_output(
        &["status", "--porcelain", "--untracked-files=normal"],
        root,
        60,
    );
    if !status.ok() || !status.text.is_empty() {
        return Err("Progressive health needs a clean checkout.".into());
    }
    if !g.progressive_complexity && g.progressive_maintainability_min.is_none() {
        return Ok(());
    }
    let head = crate::ci::resolve_commit(root, "HEAD")?;
    let after = committed(root, &head)?.ok_or("Empty project tree.")?;
    let before = committed(root, base)?;
    let old = before
        .as_ref()
        .filter(|_| head != base)
        .map(|dir| dir.path());
    let changes = coverage::Changes::read(root, base, &head)?;
    metrics::compare(old, after.path(), g, &changes)
}
