//! Line 2: whether the code is ready to ship.

use super::{DIM, GREEN, RED, RESET, YELLOW, join, paint};
use crate::util::{git, read_json, state_dir};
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
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    use std::os::unix::process::CommandExt;
    let _ = std::process::Command::new(exe)
        .args(["refresh", &root.to_string_lossy()])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .process_group(0)
        .spawn();
}

fn kimun_badge(root: &Path, head: &str) -> String {
    let cached = read_json(&state_dir(root).join("project-score.json"));
    let Some(score) = cached["score"].as_f64() else {
        if !head.is_empty() {
            refresh_in_background(root);
        }
        return format!("{DIM}health …{RESET}");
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

pub(super) fn line(root: &Path) -> String {
    let branch = git(&["rev-parse", "--abbrev-ref", "HEAD"], root);
    let dirty = git(&["status", "--porcelain"], root).lines().count();
    let mut first = format!("⎇ {}", if branch.is_empty() { "∅" } else { &branch });
    if dirty > 0 {
        first.push_str(&format!(" {YELLOW}±{dirty}{RESET}"));
    }
    let head = git(&["rev-parse", "HEAD"], root);
    let status = read_json(&state_dir(root).join("status.json"));
    let mut parts = vec![first, kimun_badge(root, &head)];
    parts.extend(
        ["change", "stage", "push"]
            .iter()
            .map(|n| gate_badge(n, &status[n])),
    );
    join(&parts)
}
