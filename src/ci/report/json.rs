//! Machine-readable results omit command strings and diagnostic output.
use super::{Outcome, Report, Step};
use crate::config::Config;
use serde_json::{Value, json};

fn result(step: &Step, name: String, cached: bool) -> Value {
    let (status, tool) = match step.outcome {
        Outcome::Passed => ("passed", None),
        Outcome::Unavailable(tool) => ("unavailable", Some(tool)),
        Outcome::Failed(_) => ("failed", None),
    };
    json!({"name":name,"status":status,"tool":tool,"seconds":step.seconds,"cached":cached})
}

fn verdict(report: &Report) -> &'static str {
    match (report.failed(), report.ok()) {
        (true, _) => "failed",
        (_, true) => "passed",
        _ => "incomplete",
    }
}

pub fn json_report(report: &Report, cfg: &Config) -> Value {
    let first_extra = report.steps.len().saturating_sub(cfg.ci.steps.len());
    // Gitleaks is always fresh, even when a project task has the same name.
    let refreshed = cfg.checks.secrets.then_some(1);
    let steps: Vec<_> = report
        .steps
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let extra = i.checked_sub(first_extra);
            let name = extra.map_or_else(|| step.name.clone(), |n| format!("ci.steps[{n}]"));
            result(step, name, report.cached && refreshed != Some(i))
        })
        .collect();
    json!({"schema_version":1,"head":report.head,"base":report.base,"status":verdict(report),"steps":steps})
}
