//! `ariki graph`: who calls a function, and what a change leaves for callers to absorb.

use super::root;
use ariki::graph;
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum GraphAction {
    /// Find candidate calls by name, without inferring which definition they use
    Callers {
        name: String,
        /// Report counts and analysis status without code, paths or symbol names
        #[arg(long)]
        json: bool,
    },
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

fn callers(name: &str, json: bool) -> Result<u8, String> {
    let report = match root() {
        Ok(dir) => graph::caller_report(&dir, name),
        Err(_) => graph::CallerReport::unavailable(0),
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&report).map_err(|_| "Cannot format caller report.")?
        );
    } else {
        display(&report);
    }
    Ok(u8::from(report.status != graph::Status::Complete))
}

fn display(report: &graph::CallerReport) {
    match report.status {
        graph::Status::Unavailable => {
            eprintln!(
                "Caller analysis unavailable. Use a bare name like parse. Check Git access, UTF-8 files and ast-grep (ariki setup)."
            );
            return;
        }
        graph::Status::Partial => {
            eprintln!("Partial analysis. Showing candidates from completed batches only.")
        }
        graph::Status::Complete => {}
    }
    println!(
        "{} candidate calls by name. Verify the target before relying on a match.",
        report.calls.len()
    );
    if report.matching_definitions.is_some_and(|n| n > 1) {
        println!("Multiple definitions share this name.");
    }
    for call in &report.calls {
        println!("{}", graph::caller_line(call).escape_debug());
    }
}

fn impact(root: &std::path::Path, base: &str) {
    let effects = graph::impact(root, base, &graph::changed_since(root, base));
    print(
        &graph::describe(&effects, usize::MAX),
        &format!("no calls left behind since {base}"),
    );
}

pub(crate) fn cmd_graph(action: GraphAction) -> Result<u8, String> {
    let base = match action {
        GraphAction::Callers { name, json } => return callers(&name, json),
        GraphAction::Impact { base } => base,
    };
    if !graph::available() {
        return Err("ariki graph reads code with ast-grep: install it (`ariki setup`)".into());
    }
    if let Some(b) = &base
        && b.starts_with('-')
    {
        return Err(format!("not a git ref: {b}"));
    }
    impact(&root()?, base.as_deref().unwrap_or("HEAD"));
    Ok(0)
}
