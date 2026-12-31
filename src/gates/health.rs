//! The code-health gates of the push tier (kimün: score, duplication, infra, docs, impact),
//! and the security scanners the project chose.

use super::{Observations, duplication, push::kimun_gates};
use crate::checks::{self, Findings};
use crate::config::{Config, Gate};
use crate::util::{Output, has_head, run_data, which};
use std::path::Path;

// A failed short report can end with metrics after Kimün has explained the failure.
fn failure_reason(out: &Output) -> String {
    let error = out
        .text
        .lines()
        .rev()
        .find(|line| line.trim_start().starts_with("error:"));
    let reason = error.unwrap_or_else(|| out.last_line());
    if reason.is_empty() {
        format!("exit {}", out.code)
    } else {
        reason.to_owned()
    }
}

/// Run one km gate: its last line when it passed; the failure is recorded otherwise.
fn km_gate(res: &mut Findings, root: &Path, label: &str, args: &[String]) {
    let mut cmd = vec!["km"];
    cmd.extend(args.iter().map(String::as_str));
    cmd.extend(["--format", "short"]);
    let out = run_data(&cmd, root, None, 300);
    if out.ok() {
        if label == "score" {
            res.note(out.last_line().to_string());
        }
        return;
    }
    let why = failure_reason(&out);
    res.fail(format!(
        "[km {label}] {why}\n  reproduce: {}",
        cmd.join(" ")
    ));
}

fn kimun_full(
    res: &mut Findings,
    root: &Path,
    base: &str,
    g: &Gate,
    observations: &mut Observations,
) {
    let comparison = duplication::baseline::comparison(res, root, base, g, observations);
    // Keep the original failure diagnostics, never publish fallback measurements.
    let mut discarded = Observations::default();
    let (trend, observations) = match comparison.as_deref() {
        Some(commit) => (commit, observations),
        None => (base, &mut discarded),
    };
    duplication::compare(res, root, trend, g, observations);
    observations.check(res, "km", "progressive_files", |res| {
        super::progressive::check_files(res, root, trend, g);
        g.progressive_complexity || g.progressive_maintainability_min.is_some()
    });
    let gates = kimun_gates(g, base, trend);
    for (label, args) in gates {
        observations.check(res, "km", label, |res| {
            dispatch(res, root, g, trend, label, &args);
            true
        });
    }
    if !g.stale_docs {
        impact(res, root, base);
    }
}

fn dispatch(res: &mut Findings, root: &Path, g: &Gate, base: &str, label: &str, args: &[String]) {
    if g.progressive_score && label == "score" {
        super::progressive::score(res, root, base, args, &g.fail_below);
    } else {
        km_gate(res, root, label, args);
    }
}

/// The blast radius of the push, as a note.
fn impact(res: &mut Findings, root: &Path, base: &str) {
    let argv = ["km", "impact", "--since-ref", base, "--format", "short"];
    let out = run_data(&argv, root, None, 300);
    if out.ok() && !out.text.is_empty() {
        res.note(out.last_line().to_string());
    }
}

/// The code-health gates (kimün) against `base`: score, duplication, infra, docs, impact;
/// then the security scanners the project chose.
pub fn health(root: &Path, cfg: &Config, base: &str) -> Findings {
    observed_health(root, cfg, base, &mut Observations::default())
}

pub(crate) fn observed_health(
    root: &Path,
    cfg: &Config,
    base: &str,
    observations: &mut Observations,
) -> Findings {
    let mut res = checks::security(root, base, &cfg.checks);
    observations.check(&mut res, "rubocop", "progressive_lint", |res| {
        checks::committed(res, root, cfg, base)
    });
    if cfg.gate.stale_docs {
        super::docs::committed(&mut res, root, base);
    }
    if which("km") && has_head(root) {
        kimun_full(&mut res, root, base, &cfg.gate, observations);
    } else {
        unavailable(&mut res, &cfg.gate);
    }
    res
}

fn unavailable(res: &mut Findings, gate: &Gate) {
    if gate.progressive_health() {
        res.fail("[km health] Progressive health requires Kimün and a commit.".into());
    } else if gate.progressive_duplication {
        res.fail("[km dups] Progressive duplication requires Kimün and a commit.".into());
    } else if !which("km") {
        res.note("km not installed: health gate skipped".into());
    }
}

#[cfg(test)]
#[path = "health_test.rs"]
mod tests;
