//! The code-health gates of the push tier (kimün: score, duplication, infra, docs, impact),
//! and the security scanners the project chose.

use super::push::kimun_gates;
use crate::checks::{self, Findings};
use crate::config::{Config, Gate};
use crate::util::{has_head, run_data, which};
use std::path::Path;

/// Run one km gate: its last line when it passed; the failure is recorded otherwise.
fn km_gate(res: &mut Findings, root: &Path, label: &str, args: &[String]) -> Option<String> {
    let cmd: Vec<&str> = ["km"]
        .into_iter()
        .chain(args.iter().map(String::as_str))
        .chain(["--format", "short"])
        .collect();
    let out = run_data(&cmd, root, None, 300);
    if out.ok() {
        return Some(out.last_line().to_string());
    }
    let last = Some(out.last_line()).filter(|l| !l.is_empty());
    let why = last.map_or_else(|| format!("exit {}", out.code), str::to_string);
    res.fail(format!(
        "[km {label}] {why}\n  reproduce: {}",
        cmd.join(" ")
    ));
    None
}

fn kimun_full(res: &mut Findings, root: &Path, base: &str, g: &Gate) {
    let trend = super::duplication::score_base(res, root, base, g);
    for (label, args) in kimun_gates(g, base, &trend) {
        let passed = km_gate(res, root, label, &args);
        if let Some(line) = passed.filter(|_| label == "score") {
            res.note(line);
        }
    }
    if !g.stale_docs {
        impact(res, root, base);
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
    let mut res = checks::security(root, base, &cfg.checks);
    checks::committed(&mut res, root, cfg, base);
    if cfg.gate.stale_docs {
        super::docs::committed(&mut res, root, base);
    }
    match (
        which("km"),
        has_head(root),
        cfg.gate.progressive_duplication,
    ) {
        (true, true, _) => kimun_full(&mut res, root, base, &cfg.gate),
        (_, _, true) => {
            res.fail("[km dups] Progressive duplication requires Kimün and a commit.".into())
        }
        (false, _, false) => res.note("km not installed: health gate skipped".into()),
        _ => (),
    }
    res
}
