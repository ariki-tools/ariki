//! Biome also treats missing and oversized inputs as unmatched. Only accept an
//! empty batch when a second run accounts for it without any diagnostics.
use crate::util::{Output, run_data};
use serde_json::Value;
use std::path::Path;

pub(super) fn notice(count: usize) -> crate::checks::Findings {
    let mut result = crate::checks::Findings::default();
    result.note(format!(
        "Biome excluded all paths in this batch ({count}). Review biome.json if unexpected."
    ));
    result
}

pub(super) fn excluded(cwd: &Path, cmd: &[&str], out: &Output) -> bool {
    if out.code != 1
        || !out
            .text
            .contains("No files were processed in the specified paths.")
    {
        return false;
    }
    let mut probe = cmd.to_vec();
    probe.extend(["--reporter=json", "--no-errors-on-unmatched"]);
    empty_batch(run_data(&probe, cwd, None, 120))
}

fn empty_batch(output: Output) -> bool {
    let Ok(report) = serde_json::from_str::<Value>(&output.text) else {
        return false;
    };
    let counts = [
        "changed",
        "unchanged",
        "skipped",
        "errors",
        "warnings",
        "infos",
        "diagnosticsNotPrinted",
    ];
    output.ok()
        && report["command"] == "lint"
        && report["diagnostics"].as_array().is_some_and(Vec::is_empty)
        && counts.iter().all(|key| report["summary"][key] == 0)
}

#[cfg(test)]
#[path = "biome_test.rs"]
mod tests;
