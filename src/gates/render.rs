use crate::checks::Findings;

/// A report for people: the verdict, then problems and notes, at most `max_lines`.
pub fn render(name: &str, res: &Findings, max_lines: usize) -> String {
    let verdict = if res.ok() { "ok" } else { "FAILED" };
    let problems = res.problems.iter().map(|p| format!("  ✗ {p}"));
    let notes = res.notes.iter().map(|n| format!("  · {n}"));
    let text: Vec<String> = std::iter::once(format!("ariki {name}: {verdict}"))
        .chain(problems)
        .chain(notes)
        .collect();
    let lines: Vec<&str> = text.iter().flat_map(|t| t.lines()).collect();
    let mut out = lines
        .iter()
        .take(max_lines)
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    if lines.len() > max_lines {
        out.push_str(&format!("\n  … {} more lines", lines.len() - max_lines));
    }
    out
}

#[cfg(test)]
#[path = "render_test.rs"]
mod tests;
