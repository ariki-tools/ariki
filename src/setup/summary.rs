use super::{INCOMPLETE, Path, targets};
pub(crate) fn language_summary(root: &Path) -> String {
    let Ok(plan) = targets::plan(root) else {
        return INCOMPLETE.into();
    };

    let names: Vec<_> = plan.tools.iter().map(|t| t.bin).collect();
    let packages = if names.is_empty() {
        "none".into()
    } else {
        names.join(", ")
    };
    let mut lines = vec![format!("  Language packages in setup: {packages}")];
    if plan.incomplete {
        lines.push(format!("  ⚠ {INCOMPLETE}"));
    }
    lines.extend(notices(plan.notes));
    lines.join("\n")
}

pub(super) fn explain(complete: bool, notes: Vec<String>) {
    for note in notices(notes) {
        eprintln!("{note}");
    }
    if !complete {
        eprintln!("{INCOMPLETE}");
    }
}

fn notices(notes: Vec<String>) -> Vec<String> {
    const LIMIT: usize = 5;
    let remaining = notes.len().saturating_sub(LIMIT);
    let mut lines: Vec<_> = notes
        .into_iter()
        .take(LIMIT)
        .map(|note| format!("  ⚠ {note}"))
        .collect();
    if remaining > 0 {
        lines.push(format!(
            "  ⚠ {remaining} more notices. Check shared settings in parent directories."
        ));
    }
    lines
}
