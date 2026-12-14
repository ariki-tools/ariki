//! `ariki graph`: who calls a function, and what a change leaves for callers to absorb.

use super::root;
use ariki::graph;
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum GraphAction {
    /// Every call of a function, and the function each sits in
    Callers { name: String },
    /// Calls of functions the change removed or re-signed that it left as they were
    Impact {
        /// Git ref to compare against (default: HEAD, the uncommitted changes)
        #[arg(long)]
        base: Option<String>,
    },
}

fn print(lines: &[String], none: &str) {
    lines.iter().for_each(|l| println!("{l}"));
    if lines.is_empty() {
        println!("{none}");
    }
}

fn callers(root: &std::path::Path, name: &str) {
    let found = graph::callers(root, name);
    let lines: Vec<String> = found.iter().map(graph::caller_line).collect();
    print(&lines, &format!("no calls of `{name}` found"));
}

fn impact(root: &std::path::Path, base: &str) {
    let effects = graph::impact(root, base, &graph::changed_since(root, base));
    print(
        &graph::describe(&effects, usize::MAX),
        &format!("no calls left behind since {base}"),
    );
}

pub(crate) fn cmd_graph(action: GraphAction) -> Result<u8, String> {
    if !graph::available() {
        return Err("ariki graph reads code with ast-grep: install it (`ariki setup`)".into());
    }
    if let GraphAction::Impact { base: Some(b) } = &action
        && b.starts_with('-')
    {
        return Err(format!("not a git ref: {b}"));
    }
    let root = root()?;
    match action {
        GraphAction::Callers { name } => callers(&root, &name),
        GraphAction::Impact { base } => impact(&root, base.as_deref().unwrap_or("HEAD")),
    }
    Ok(0)
}
