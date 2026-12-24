//! A failure outweighs a missing tool. Only complete passes can be signed.
/// Missing optional tooling prevents signoff without blocking local development.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Summary(String),
    Failed(String),
    Unavailable(&'static str),
}

/// One check and how it went.
#[derive(Debug, Clone)]
pub struct Step {
    pub name: String,
    pub outcome: Outcome,
    pub seconds: f64,
}

impl Step {
    pub(super) fn passed(&self) -> bool {
        matches!(self.outcome, Outcome::Passed | Outcome::Summary(_))
    }

    pub(super) fn failed(&self) -> bool {
        matches!(self.outcome, Outcome::Failed(_))
    }
}

pub struct Report {
    pub base: String,
    pub head: String,
    pub cached: bool,
    pub steps: Vec<Step>,
}

impl Report {
    /// Every step ran and passed, so the commit is eligible for signoff.
    pub fn ok(&self) -> bool {
        self.steps.iter().all(Step::passed)
    }

    /// A real failure takes priority over missing optional tools.
    pub fn failed(&self) -> bool {
        self.steps.iter().any(Step::failed)
    }
}
