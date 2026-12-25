//! Use full precision, including changes too small to appear in the displayed grade.
use serde::Deserialize;

#[derive(Deserialize)]
pub(super) struct Trend {
    git_ref: String,
    before: Score,
    after: Score,
}

#[derive(Deserialize)]
struct Score {
    score: f64,
    grade: String,
    files: usize,
}

fn rank(grade: &str) -> Result<usize, String> {
    "F-- F- F D- D D+ C- C C+ B- B B+ A- A A+ A++"
        .split_whitespace()
        .position(|g| g == grade)
        .ok_or_else(|| "Unknown Kimün grade.".to_string())
}

impl Score {
    fn meets(&self, target: usize) -> Result<bool, String> {
        if self.files == 0 || !(0.0..=100.0).contains(&self.score) {
            return Err("Need a measured project score.".into());
        }
        Ok(rank(&self.grade)? >= target)
    }

    fn inherits(&self, old: &Self, goal: usize, distinct: bool) -> Result<bool, String> {
        if !distinct || old.meets(goal)? {
            return Ok(false);
        }
        self.holds(old)
    }

    fn holds(&self, old: &Self) -> Result<bool, String> {
        Ok(self.score >= old.score && rank(&self.grade)? >= rank(&old.grade)?)
    }
}

impl Trend {
    pub(super) fn judge(&self, base: &str, head: &str, target: &str) -> Result<String, String> {
        if self.git_ref != base {
            return Err("Score report does not match the merge base.".into());
        }
        let (old, new) = (&self.before, &self.after);
        let goal = rank(target)?;
        let inherited = new.inherits(old, goal, base != head)?;
        let summary = format!(
            "base {base} {:.6} {} -> head {:.6} {}, target {target}",
            old.score, old.grade, new.score, new.grade
        );
        if new.meets(goal)? {
            return Ok(format!("[km score] {summary}"));
        }
        if !inherited {
            return Err(format!(
                "{summary}. Below target without a stable inherited baseline."
            ));
        }
        Ok(format!("[km score] {summary} (inherited)"))
    }
}

#[cfg(test)]
#[path = "scores_test.rs"]
mod tests;
