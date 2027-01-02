//! Pick one next step. Never run a suggested command or trust a previous report.
mod action;
mod advice;
mod checkout;
mod state;

use super::load;
use ariki::util::which;
use serde::Serialize;
use state::{Snapshot, State};
use std::path::Path;

#[derive(clap::Args)]
pub(crate) struct GuideArgs {
    /// Choose a task before inspecting the checkout
    #[arg(long, value_enum, default_value_t = Task::Change)]
    task: Task,
    /// Return a schema 1 recommendation without paths or setup hints
    #[arg(long)]
    json: bool,
}

#[derive(Clone, Copy, clap::ValueEnum, Serialize)]
#[serde(rename_all = "snake_case")]
enum Task {
    /// Check the current change
    Change,
    /// Decide whether to check pending edits or compare a CI report
    Resume,
    /// Find activity for this checkout
    History,
    /// Diagnose local hook registrations
    Hooks,
    /// Look for callers affected by a change
    Impact,
}

pub(crate) fn cmd_guide(args: GuideArgs) -> Result<u8, String> {
    let dir = checkout::locate()?;
    let snapshot = match dir.as_deref() {
        Some(path) => state::inspect(path)?,
        None => Snapshot {
            state: State::Outside,
            tracked_diff: false,
        },
    };
    let action = action::recommend(args.task, &snapshot);
    let advice = action.advice(args.task);
    if args.json {
        let row = serde_json::json!({
            "schema":1, "task":args.task, "state":snapshot.state, "action":action, "advice":advice
        });
        println!("{row}");
    } else if let Some(path) = dir.filter(|_| matches!(args.task, Task::Change)) {
        change(&path, advice)?;
    } else {
        println!("{advice}");
    }
    Ok(0)
}

fn change(root: &Path, advice: &str) -> Result<(), String> {
    let cfg = load(root)?;
    println!("{advice}");
    setup_hints(root);
    if let Some(scanner) = cfg.checks.required_sast {
        println!(
            "This project requires {} on push and in CI. Run ariki push-check in a clean, trusted checkout to test it.",
            scanner.name()
        );
    }
    Ok(())
}
fn setup_hints(root: &Path) {
    if !root.join(".ariki.toml").exists() {
        println!(
            "You can start without setup. Run ariki init only when you want to add configuration and automatic hooks."
        );
    }
    if !which("km") {
        println!(
            "Install kimün (km) for code health feedback. Run ariki doctor to see available tools."
        );
    }
}
