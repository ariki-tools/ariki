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
    lines.extend(plan.notes);
    lines.join("\n")
}

pub(super) fn explain(complete: bool, notes: Vec<String>) {
    for note in notes {
        eprintln!("{note}");
    }
    if !complete {
        eprintln!("{INCOMPLETE}");
    }
}
