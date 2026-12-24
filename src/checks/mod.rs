//! Static checks, from the cheapest to the widest.
//!
//! Tier 0, one edited file: linters and `km cogcom` of that file (milliseconds).
//! Tier 1, the change: the stage (pre-commit) or the working changes (agent stop), each
//! touched file as it will be committed, against HEAD (sub-second). Tier 2 is in gates.

mod added;
mod agent_rules;
mod choices;
mod deny;
mod format;
mod formatters;
mod kimun;
mod lint;
mod locks;
mod osv;
mod osv_report;
mod osv_scan;
mod profiles;
mod progressive;
mod report;
mod rubocop;
mod sast;
mod security;
mod snapshot;
mod stacks;
mod tool;
mod trivy;
mod trivy_guard;

pub(crate) use added::{covers, parse as added_ranges};
pub use agent_rules::agent_rules;
pub use choices::{Choice, choices};
pub use format::format;
pub use kimun::{km_functions, project_score};
pub(crate) use lint::gitleaks;
pub use lint::{lint, secrets_files, secrets_staged};
pub use locks::is_lockfile;
pub(crate) use progressive::{change_tools, committed};
pub use security::security;
pub use snapshot::{Source, snapshot_gate, write_files};

use crate::config::Checks;
use std::collections::BTreeSet;
use std::path::Path;

/// The per-file linters and the stack profiles the project chose, minus the tools in `skip`.
pub fn tools(root: &Path, files: &[String], skip: &BTreeSet<&str>, c: &Checks) -> Findings {
    let mut res = Findings::default();
    if c.linters {
        res.extend(lint(root, files, skip));
    }
    if c.profiles {
        res.extend(profiles::profiles(root, files, skip));
    }
    res
}

/// What a check found: problems fail the gate, notes inform.
#[derive(Default, Debug)]
pub struct Findings {
    pub problems: Vec<String>,
    pub notes: Vec<String>,
    pub unavailable: BTreeSet<&'static str>,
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

    pub(super) fn skipped(&mut self, tool: &'static str, reason: String) {
        self.unavailable.insert(tool);
        self.note(reason);
    }

    pub fn extend(&mut self, other: Findings) {
        self.unavailable.extend(other.unavailable);
        self.problems.extend(other.problems);
        self.notes.extend(other.notes);
    }
}
