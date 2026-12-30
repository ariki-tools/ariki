//! A read-only inventory. Only compare families with evidence of an installation.
use super::githooks::{HOOKS, named};
use crate::{
    adapters::Agent,
    wiring::{hook_file, inventory},
};
use serde::Serialize;
use std::path::Path;

#[derive(Default, Serialize)]
struct Report {
    not_detected: Vec<&'static str>,
    checked: Vec<&'static str>,
    changes: Vec<Change>,
    unknown: Vec<&'static str>,
}

#[derive(Serialize)]
struct Change {
    id: String,
    path: &'static str,
    scope: &'static str,
    reason: &'static str,
    next_action: &'static str,
}

impl Report {
    fn collect(
        &mut self,
        name: &'static str,
        state: inventory::State,
        change: impl Fn(&str) -> Change,
    ) {
        if state.uncertain {
            self.unknown.push(name);
        }
        if state.detected {
            self.checked.push(name);
            self.changes
                .extend(state.missing.iter().map(|id| change(id)));
        } else if !state.uncertain {
            self.not_detected.push(name);
        }
    }

    fn result(&self) -> (&'static str, u8) {
        if self.checked.is_empty() || !self.unknown.is_empty() {
            ("unknown", 2)
        } else if self.changes.is_empty() {
            ("current", 0)
        } else {
            ("pending", 1)
        }
    }
}

impl Change {
    fn render(&self) {
        println!(
            "  Missing {} in {}. Run {}.",
            self.id, self.path, self.next_action
        );
    }

    fn git(name: &str) -> Self {
        Self {
            id: format!("git.{name}"),
            path: "Git configuration",
            scope: "effective_git",
            reason: "missing_named_hook",
            next_action: "ariki doctor",
        }
    }

    fn handler(agent: Agent, event: &str) -> Self {
        Self {
            id: format!("{}.{event}", agent.name()),
            path: hook_file(agent),
            scope: "project",
            reason: "missing_handler",
            next_action: "ariki doctor --hooks",
        }
    }
}

fn git(root: &Path) -> inventory::State {
    let Ok(data) = named::entries(root) else {
        return inventory::State::unknown();
    };
    let mut state = inventory::State::default();
    for (event, name) in HOOKS {
        let found = match named::matches(&data, event, name) {
            None => Some(false),
            Some(true) => Some(true),
            Some(false) => None,
        };
        state.record(name.to_owned(), found);
    }
    state
}

fn inspect(root: Option<&Path>) -> Report {
    let mut report = Report::default();
    let Some(root) = root else {
        report.unknown.push("repository");
        return report;
    };
    report.collect("git", git(root), Change::git);
    for agent in Agent::ALL {
        report.collect(agent.name(), inventory::inspect(root, agent), |event| {
            Change::handler(agent, event)
        });
    }
    report
}

#[derive(Serialize)]
struct Output {
    schema: u8,
    version: &'static str,
    status: &'static str,
    #[serde(flatten)]
    report: Report,
}

fn group(label: &str, names: &[&str]) {
    if !names.is_empty() {
        println!("  {label}: {}", names.join(", "));
    }
}

impl Output {
    fn render(&self) {
        println!("Ariki hook registrations: {}", self.status);
        group("Checked", &self.report.checked);
        group("Not detected", &self.report.not_detected);
        group("Review", &self.report.unknown);
        println!("  Trust and execution were not checked.");
        for change in &self.report.changes {
            change.render();
        }
        if self.status == "unknown" {
            println!("  Cannot confirm setup. Inspect the checkout and run ariki doctor --hooks.");
        }
    }
}

pub fn check(root: Option<&Path>, json: bool) -> u8 {
    let report = inspect(root);
    let (status, code) = report.result();
    let output = Output {
        schema: 1,
        version: env!("CARGO_PKG_VERSION"),
        status,
        report,
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&output).expect("fixed report fields")
        );
    } else {
        output.render();
    }
    code
}
