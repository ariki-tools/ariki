//! `ariki index`: build the precise indexes the project chose, now or in the background, and
//! show how the last run went.

use super::{load, root};
use ariki::index;
use serde_json::Value;

fn line(r: &Value) -> String {
    let mark = if r["ok"] == true { "✓" } else { "✗" };
    let note = r["note"].as_str().filter(|n| !n.is_empty());
    let note = note.map(|n| format!(" · {n}")).unwrap_or_default();
    format!(
        "  {mark} {:16} {:24} {}s{note}",
        r["tool"].as_str().unwrap_or_default(),
        r["dir"].as_str().unwrap_or_default(),
        r["seconds"]
    )
}

fn show(results: &[Value]) {
    results.iter().for_each(|r| println!("{}", line(r)));
}

fn status(root: &std::path::Path) -> u8 {
    let last = index::status(root);
    match last["results"].as_array() {
        None => println!("no index yet: `ariki index` builds one"),
        Some(results) => {
            let fresh = index::state(root).is_some_and(|s| last["state"] == s.as_str());
            let when = if fresh {
                "the code as it is"
            } else {
                "an older state of the code"
            };
            println!(
                "last index: {when} ({})",
                last["state"].as_str().unwrap_or_default()
            );
            show(results);
        }
    }
    0
}

pub(crate) fn cmd_index(background: bool, show_status: bool, auto: bool) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    if show_status {
        return Ok(status(&root));
    }
    if index::chosen(&root, &cfg).is_empty() {
        let tools: Vec<&str> = index::INDEXERS.iter().map(|i| i.tool).collect();
        println!(
            "no indexer chosen: pin one in mise or list it in [index] tools ({})",
            tools.join(", ")
        );
        return Ok(0);
    }
    if background {
        ariki::util::spawn_background(&["index"], &root);
        return Ok(0);
    }
    match index::index(&root, &cfg, !auto) {
        Some(results) => show(&results),
        None => println!("another index run is going on"),
    }
    Ok(0)
}
