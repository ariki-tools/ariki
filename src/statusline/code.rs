//! Line 2: whether the code is ready to ship.

use super::{DIM, GREEN, RED, RESET, YELLOW, join, paint};
use crate::util::{git, read_json, spawn_background, state_dir};
use serde_json::Value;
use std::path::Path;

fn gate_badge(name: &str, g: &Value) -> String {
    match g["ok"].as_bool() {
        None => format!("{DIM}{name} –{RESET}"),
        Some(true) => format!("{GREEN}{name} ✓{RESET}"),
        Some(false) => format!("{RED}{name} ✗{}{RESET}", g["problems"]),
    }
}

fn refresh_in_background(root: &Path) {
    let lock = state_dir(root).join("refresh.lock");
    let fresh = std::fs::metadata(&lock)
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 120));
    if fresh || std::fs::write(&lock, "").is_err() {
        return;
    }
    spawn_background(&["refresh", &root.to_string_lossy()], root);
}

fn waiting_for_score(root: &Path, head: &str) -> String {
    if !head.is_empty() {
        refresh_in_background(root)
    }
    format!("{DIM}health …{RESET}")
}

fn kimun_badge(root: &Path, head: &str) -> String {
    let cached = read_json(&state_dir(root).join("project-score.json"));
    let Some(score) = cached["score"].as_f64() else {
        return waiting_for_score(root, head);
    };
    let stale = cached["head"].as_str() != Some(head);
    if stale {
        refresh_in_background(root);
    }
    let text = format!(
        "health {} {score:.1}{}",
        cached["grade"].as_str().unwrap_or(""),
        if stale { "…" } else { "" }
    );
    paint(100.0 - score, 13.0, 27.0, &text)
}

fn branch_badge(root: &Path) -> String {
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"], root);
    let dirty = git(&["status", "--porcelain"], root).lines().count();
    let mut first = format!("⎇ {}", if branch.is_empty() { "∅" } else { &branch });
    if dirty > 0 {
        first.push_str(&format!(" {YELLOW}±{dirty}{RESET}"));
    }
    let behind = git(&["rev-list", "--count", "HEAD..origin/HEAD"], root);
    if !matches!(behind.as_str(), "" | "0") {
        first.push_str(&format!(" {YELLOW}↓{behind}{RESET}"));
    }
    first
}

pub(super) fn line(root: &Path) -> String {
    let head = git(&["rev-parse", "HEAD"], root);
    let state = state_dir(root);
    let status = read_json(&state.join("status.json"));
    let mut parts = vec![branch_badge(root), kimun_badge(root, &head)];
    if crate::telemetry::activity::recent_warning(&state, root) {
        parts.push(format!("{YELLOW}hooks ⚠ ariki doctor --hooks{RESET}"));
    }
    parts.extend(
        ["change", "stage", "push", "ci"]
            .iter()
            .map(|n| gate_badge(n, &status[n])),
    );
    join(&parts)
}
