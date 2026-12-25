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
    #[serde(deserialize_with = "Option::deserialize")]
    score: Option<f64>,
    #[serde(deserialize_with = "Option::deserialize")]
    grade: Option<String>,
    files: usize,
}

fn rank(grade: &str) -> Result<usize, String> {
    "F-- F- F D- D D+ C- C C+ B- B B+ A- A A+ A++"
        .split_whitespace()
        .position(|g| g == grade)
        .ok_or_else(|| "Unknown Kimün grade.".to_string())
}

impl Score {
    fn measured(&self) -> Result<Option<Point>, String> {
        if self.files == 0 && self.score.is_none() && self.grade.is_none() {
            return Ok(None);
        }
        let Some(value) = self.score.filter(|v| (0.0..=100.0).contains(v)) else {
            return Err("Missing or invalid Kimün score.".into());
        };
        if self.files == 0 {
            return Err("Score reported without files.".into());
        }
        let grade = rank(self.grade.as_deref().unwrap_or_default())?;
        Ok(Some((grade, value)))
    }

    fn describe(&self) -> String {
        match (&self.grade, self.score) {
            (Some(grade), Some(value)) => format!("{value:.6} {grade}"),
            _ => "no code".into(),
        }
    }
}

impl Trend {
    pub(super) fn judge(&self, base: &str, head: &str, target: &str) -> Result<String, String> {
        if self.git_ref != base {
            return Err("Score report does not match the merge base.".into());
        }
        let summary = format!(
            "base {base} {} -> head {}, target {target}",
            self.before.describe(),
            self.after.describe()
        );
        let previous = self.before.measured()?.filter(|_| base != head);
        let goal = rank(target)?;
        let current = self.after.measured()?;
        verdict(previous, current, goal, summary)
    }
}

type Point = (usize, f64);

fn verdict(
    previous: Option<Point>,
    current: Option<Point>,
    goal: usize,
    summary: String,
) -> Result<String, String> {
    let Some(point) = current else {
        return ungraded(previous, summary);
    };
    if point.0 >= goal {
        return Ok(format!("[km score] {summary}"));
    }
    if holds(previous, point) {
        return Ok(format!("[km score] {summary} (inherited)"));
    }
    Err(format!(
        "{summary}. Below target without a stable inherited baseline."
    ))
}

fn ungraded(previous: Option<Point>, summary: String) -> Result<String, String> {
    if previous.is_some() {
        return Err(format!(
            "{summary}. All measured code disappeared. Check scope and exclusions."
        ));
    }
    Ok(format!("[km score] {summary} (nothing to grade)"))
}

fn holds(before: Option<Point>, (grade, score): Point) -> bool {
    before.is_some_and(|(old_grade, old_score)| grade >= old_grade && score >= old_score)
}

#[cfg(test)]
#[path = "scores_test.rs"]
mod tests;
