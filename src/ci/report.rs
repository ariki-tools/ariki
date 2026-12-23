//! What `ariki ci` prints: one line per step, then the output of what failed.

use super::{Report, Step};

fn header(report: &Report) -> String {
    let verdict = if report.ok() { "ok" } else { "FAILED" };
    let cached = if report.cached {
        " (reused cached project checks)"
    } else {
        ""
    };
    let head = &report.head[..report.head.len().min(10)];
    format!("ariki ci {head}: {verdict}{cached}")
}

fn step_line(s: &Step) -> String {
    let mark = if s.ok { "✓" } else { "✗" };
    format!("  {mark} {:10} {:>6.1}s", s.name, s.seconds)
}

fn detail(s: &Step) -> Option<String> {
    (!s.detail.is_empty() && (!s.ok || s.name == "health"))
        .then(|| format!("\n[{}]\n{}", s.name, s.detail))
}

pub fn render(report: &Report) -> String {
    let steps = report.steps.iter();
    std::iter::once(header(report))
        .chain(steps.clone().map(step_line))
        .chain(steps.filter_map(detail))
        .collect::<Vec<_>>()
        .join("\n")
}
