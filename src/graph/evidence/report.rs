//! Aggregate completed batches only. Detailed locations stay out of JSON.
use crate::graph::{Caller, Scan};
use serde::Serialize;

#[derive(PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Complete,
    Partial,
    Unavailable,
}

#[derive(Serialize)]
pub struct CallerReport {
    schema_version: u8,
    evidence: &'static str,
    pub status: Status,
    batches_total: usize,
    batches_completed: usize,
    candidate_calls: Option<usize>,
    pub matching_definitions: Option<usize>,
    #[serde(skip)]
    pub calls: Vec<Caller>,
}

impl CallerReport {
    pub fn unavailable(total: usize) -> Self {
        Self {
            schema_version: 1,
            evidence: "name_only",
            status: Status::Unavailable,
            batches_total: total,
            batches_completed: 0,
            candidate_calls: None,
            matching_definitions: None,
            calls: Vec::new(),
        }
    }

    pub(super) fn include(&mut self, scan: Scan, name: &str) {
        self.batches_completed += 1;
        self.calls.extend(scan.callers(name));
        let matches = scan.defs.iter().filter(|d| d.name == name).count();
        *self.matching_definitions.get_or_insert(0) += matches;
    }

    pub(super) fn finish(mut self) -> Self {
        self.status = match (self.batches_completed, self.batches_total) {
            (done, total) if done == total => Status::Complete,
            (0, _) => return self,
            _ => Status::Partial,
        };
        self.candidate_calls = Some(self.calls.len());
        self.matching_definitions.get_or_insert(0);
        self
    }
}
