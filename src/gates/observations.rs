//! Fresh gate timings. No project strings, tool output or inferred causes.
use crate::checks::Findings;
use serde::Serialize;
use std::time::Instant;

#[derive(Default, Serialize)]
#[serde(transparent)]
pub struct Observations(Vec<Observation>);

#[derive(Serialize)]
struct Observation {
    provider: &'static str,
    check: &'static str,
    status: &'static str,
    duration_ms: u128,
}

impl Observations {
    // Two checks can independently report the same unavailable tool.
    pub(super) fn check(
        &mut self,
        findings: &mut Findings,
        provider: &'static str,
        check: &'static str,
        run: impl FnOnce(&mut Findings) -> bool,
    ) {
        let mut local = Findings::default();
        let start = Instant::now();
        let applicable = run(&mut local);
        let duration_ms = start.elapsed().as_millis();
        let status = outcome(&local, applicable);
        findings.extend(local);
        let Some(status) = status else { return };
        self.0.push(Observation {
            provider,
            check,
            status,
            duration_ms,
        });
    }
}

fn outcome(local: &Findings, applicable: bool) -> Option<&'static str> {
    match (local.ok(), local.unavailable.is_empty(), applicable) {
        (false, _, _) => Some("failed"),
        (_, false, _) => Some("unavailable"),
        (_, _, true) => Some("passed"),
        _ => None,
    }
}
