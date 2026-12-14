//! Static checks, from the cheapest to the widest.
//!
//! Tier 0, one edited file: linters and `km cogcom` of that file (milliseconds).
//! Tier 1, the change: the stage (pre-commit) or the working changes (agent stop), each
//! touched file as it will be committed, against HEAD (sub-second). Tier 2 is in gates.

mod added;
mod agent_rules;
mod format;
mod formatters;
mod kimun;
mod lint;
mod snapshot;

pub use agent_rules::agent_rules;
pub use format::format;
pub use kimun::{km_functions, project_score};
pub use lint::{lint, secrets_files, secrets_staged};
pub use snapshot::{Source, snapshot_gate};

/// What a check found: problems fail the gate, notes inform.
#[derive(Default, Debug)]
pub struct Findings {
    pub problems: Vec<String>,
    pub notes: Vec<String>,
}

impl Findings {
    pub fn ok(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn fail(&mut self, msg: String) {
        self.problems.push(msg);
    }

    pub fn note(&mut self, msg: String) {
        self.notes.push(msg);
    }

    pub fn extend(&mut self, other: Findings) {
        self.problems.extend(other.problems);
        self.notes.extend(other.notes);
    }
}
