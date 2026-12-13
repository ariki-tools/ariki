//! What an agent hears when a session starts (~80 tokens): the bar, where to work, and the
//! project's own tasks. Facts only, from caches and git; nothing here is slow.

use crate::config::Config;
use crate::project::just;
use crate::util::{git, read_json, state_dir};
use crate::worktree;
use std::path::Path;

fn health(root: &Path) -> String {
    let cached = read_json(&state_dir(root).join("project-score.json"));
    cached["score"].as_f64().map_or(String::new(), |s| {
        format!(
            " Project health at HEAD: {} ({s:.1}).",
            cached["grade"].as_str().unwrap_or("")
        )
    })
}

/// Where to work: never on the base; a branch behind the base is synced first.
fn workplace(root: &Path, cfg: &Config) -> String {
    let branch = git(&["symbolic-ref", "--short", "-q", "HEAD"], root);
    if cfg.worktree.protect_base && cfg.guard.protected_branches.contains(&branch) {
        return format!(
            " You are on {branch}, where commits fail: before editing, run `ariki wt new <short-name>` and work in the folder it prints."
        );
    }
    let base = worktree::base_branch(root, cfg);
    let base_ref = worktree::base_ref(root, &base);
    let target = worktree::parent(root, &branch, &base, &base_ref, false);
    match worktree::behind(root, &target) {
        0 => String::new(),
        n => format!(" This branch is {n} commits behind {target}: run `ariki wt sync` first."),
    }
}

fn tasks(root: &Path) -> String {
    let Some(text) = just::justfile(root) else {
        return String::new();
    };
    let names: Vec<String> = just::recipes(&text)
        .into_iter()
        .filter(|r| r != "default")
        .take(8)
        .map(|r| format!("`just {r}`"))
        .collect();
    format!(" Project tasks: {}.", names.join(", "))
}

pub fn session_context(root: &Path, cfg: &Config) -> String {
    format!(
        "ariki quality gates are on.{}{}{} Each edit is checked (linters, cognitive complexity ≤ {}); \
         when you finish, what this session changed is gated against HEAD; commits gate only the stage; `ariki ci` \
         runs the whole CI locally before a push. Never bypass hooks (--no-verify).",
        health(root),
        workplace(root, cfg),
        tasks(root),
        cfg.gate.cognitive_max
    )
}

#[cfg(test)]
#[path = "briefing_test.rs"]
mod tests;
