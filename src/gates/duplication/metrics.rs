//! Measure volume and ratio separately so unrelated growth cannot cancel added debt.
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Metrics {
    pub(super) duplication_percentage: f64,
    pub(super) duplicate_groups: usize,
    pub(super) duplicated_lines: usize,
    pub(super) total_code_lines: usize,
}

impl Metrics {
    pub(super) fn consistent(&self) -> bool {
        let expected = self.duplicated_lines as f64 * 100.0 / self.total_code_lines.max(1) as f64;
        self.duplicated_lines <= self.total_code_lines
            && (self.duplication_percentage - expected).abs() < 0.0001
            && (self.duplicated_lines == 0) == (self.duplicate_groups == 0)
    }

    fn describe(&self) -> String {
        format!(
            "{:.4}% ({}/{} lines)",
            self.duplication_percentage, self.duplicated_lines, self.total_code_lines
        )
    }

    pub(super) fn summary(&self, base: &str, before: &Self, limit: f64) -> String {
        format!(
            "[km dups] base {base} {} -> head {}, target {limit}%",
            before.describe(),
            self.describe()
        )
    }

    pub(super) fn regression(&self, before: &Self, limit: f64) -> Result<(), String> {
        if self.duplication_percentage > limit.max(before.duplication_percentage) {
            return Err("Duplication increased above the project target.".into());
        }
        if self.duplicated_lines > before.duplicated_lines {
            let growth = self.duplicated_lines - before.duplicated_lines;
            return Err(format!(
                "{growth} more duplicated lines than the merge base."
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "metrics_test.rs"]
mod tests;
