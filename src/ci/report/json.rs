//! Machine-readable results omit command strings and diagnostic output.
use super::{Outcome, Report, Step};
use crate::config::Config;
use serde_json::{Value, json};

fn result(step: &Step, name: String, cached: bool) -> Value {
    let (status, tool) = match step.outcome {
        Outcome::Passed | Outcome::Summary(_) => ("passed", None),
        Outcome::Unavailable(tool) => ("unavailable", Some(tool)),
        Outcome::Failed(_) => ("failed", None),
    };
    json!({"name":name,"status":status,"tool":tool,"seconds":step.seconds,"cached":cached})
}

pub(super) fn verdict(report: &Report) -> &'static str {
    match (report.failed(), report.ok()) {
        (true, _) => "failed",
        (_, true) => "passed",
        _ => "incomplete",
    }
}

pub fn json_report(report: &Report, cfg: &Config) -> Value {
    let first_extra = report.steps.len().saturating_sub(cfg.ci.steps.len());
    // Gitleaks is always fresh, even when a project task has the same name.
    let refreshed = crate::ci::plan::plan(cfg, &report.base, &report.head)
        .iter()
        .position(|(_, check)| matches!(check, crate::ci::plan::Check::Secrets(_)))
        .map(|index| index + 1);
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
    json!({"skipped":skipped(cfg),"schema_version":1,"head":report.head,"base":report.base,"status":verdict(report),"steps":steps})
}

fn skipped(cfg: &Config) -> Vec<Value> {
    [
        ("secrets", !cfg.checks.secrets, "disabled"),
        ("security", !cfg.checks.security, "disabled"),
        ("lint", cfg.checks.lint.trim().is_empty(), "not_configured"),
        ("test", cfg.checks.test.trim().is_empty(), "not_configured"),
    ]
    .into_iter()
    .filter(|(_, skip, _)| *skip)
    .map(|(name, _, reason)| json!({"name":name,"reason":reason}))
    .collect()
}
