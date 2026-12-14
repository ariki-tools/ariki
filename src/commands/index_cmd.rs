//! `ariki index`: build the precise indexes the project chose, now or in the background, and
//! show how the last run went.

use super::{load, root};
use ariki::index;
use serde_json::Value;
use std::path::Path;

fn line(r: &Value) -> String {
    let mark = if r["ok"] == true { "✓" } else { "✗" };
    let text = |key: &str| r[key].as_str().unwrap_or_default().to_string();
    let note = Some(text("note")).filter(|n| !n.is_empty());
    let note = note.map(|n| format!(" · {n}")).unwrap_or_default();
    let (tool, dir) = (text("tool"), text("dir"));
    format!("  {mark} {tool:16} {dir:24} {}s{note}", r["seconds"])
}

fn show(results: &[Value]) {
    results.iter().for_each(|r| println!("{}", line(r)));
}

/// How the last run went, and whether it read the code as it is now.
fn status(root: &Path) {
    let last = index::status(root);
    let Some(results) = last["results"].as_array() else {
        println!("no index yet: `ariki index` builds one");
        return;
    };
    let state = last["state"].as_str().unwrap_or_default();
    let fresh = index::state(root).is_some_and(|s| s == state);
    let when = ["an older state of the code", "the code as it is"][usize::from(fresh)];
    println!("last index: {when} ({state})");
    show(results);
}

fn nothing_chosen() {
    let tools: Vec<&str> = index::INDEXERS.iter().map(|i| i.tool).collect();
    let tools = tools.join(", ");
    println!("no indexer chosen: pin one in mise or list it in [index] tools ({tools})");
}

/// Start a run detached; an automatic one stays automatic, so it runs only what was trusted.
fn detached(root: &Path, auto: bool) {
    let args = [&["index"][..], &["index", "--auto"][..]][usize::from(auto)];
    ariki::util::spawn_background(args, root);
}

/// A run now: by hand, or automatic (`--auto`, only what a run by hand trusted).
fn run_now(root: &Path, cfg: &ariki::config::Config, by_hand: bool) {
    match index::index(root, cfg, by_hand) {
        Some(results) => show(&results),
        None => println!("another index run is going on"),
    }
}

pub(crate) fn cmd_index(background: bool, show_status: bool, auto: bool) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    match (
        show_status,
        background,
        index::chosen(&root, &cfg).is_empty(),
    ) {
        (true, _, _) => status(&root),
        (_, _, true) if !auto => nothing_chosen(),
        (_, true, _) => detached(&root, auto),
        _ => run_now(&root, &cfg, !auto),
    }
    Ok(0)
}
