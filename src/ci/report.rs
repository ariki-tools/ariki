//! What `ariki ci` prints: one line per step, then the output of what failed.

use super::{Outcome, Report, Step};
mod json;
pub use json::json_report;

fn header(report: &Report) -> String {
    let verdict = match json::verdict(report) {
        "failed" => "FAILED",
        "passed" => "ok",
        other => other,
    };
    let cached = if report.cached {
        " (reused cached project checks)"
    } else {
        ""
    };
    let head = &report.head[..report.head.len().min(10)];
    format!("ariki ci {head}: {verdict}{cached}")
}

fn step_line(s: &Step) -> String {
    let mark = match s.outcome {
        Outcome::Passed | Outcome::Summary(_) => "✓",
        Outcome::Failed(_) => "✗",
        Outcome::Unavailable(tool @ ("km" | "gitleaks")) => {
            return format!("  - {:10} unavailable ({tool} not found on PATH)", s.name);
        }
        Outcome::Unavailable(tool) => {
            return format!("  - {:10} unavailable ({tool} scan incomplete)", s.name);
        }
    };
    format!("  {mark} {:10} {:>6.1}s", s.name, s.seconds)
}

fn failure(s: &Step) -> Option<String> {
    match &s.outcome {
        Outcome::Failed(detail) | Outcome::Summary(detail) if !detail.is_empty() => {
            Some(format!("\n[{}]\n{detail}", s.name))
        }
        _ => None,
    }
}

pub fn render(report: &Report) -> String {
    let steps = report.steps.iter();
    std::iter::once(header(report))
        .chain(steps.clone().map(step_line))
        .chain(steps.filter_map(failure))
        .collect::<Vec<_>>()
        .join("\n")
}
