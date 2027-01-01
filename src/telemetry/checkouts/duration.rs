//! Keep a weighted histogram instead of retaining a row for each event.
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Default, Serialize)]
pub(super) struct Durations {
    pub(super) n: usize,
    pub(super) p50: Option<u64>,
    pub(super) p95: Option<u64>,
    #[serde(skip)]
    samples: BTreeMap<u64, usize>,
}

impl Durations {
    pub(super) fn record(&mut self, ms: i64) {
        if ms > 0 {
            self.n += 1;
            *self.samples.entry(ms as u64).or_default() += 1;
        }
    }

    // Keep the zero-based ranks used by the existing stats command.
    fn at_rank(&self, rank: usize) -> Option<u64> {
        let mut seen = 0;
        self.samples.iter().find_map(|(&ms, count)| {
            seen += count;
            (seen > rank).then_some(ms)
        })
    }

    pub(super) fn summarize(&mut self) {
        self.p50 = self.at_rank(self.n / 2);
        self.p95 = self.at_rank(self.n * 95 / 100);
        self.samples.clear();
    }
}
