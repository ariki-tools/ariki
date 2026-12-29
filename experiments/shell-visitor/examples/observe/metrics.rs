use ariki::guard::Decision;
use serde::Serialize;
use std::time::Duration;

#[derive(Default, Serialize)]
pub struct Totals {
    pub compared: u64,
    pub controls: u64,
    pub restricted_controls: u64,
    pub unresolved_controls: u64,
    pub unchanged: u64,
    pub allow_to_ask: u64,
    pub allow_to_deny: u64,
    pub ask_to_deny: u64,
    pub weaker: u64,
    pub unresolved: u64,
    pub unmeasured: u64,
    pub shadow_over_20ms: u64,
}

impl Totals {
    pub fn control(&mut self, decision: Decision, partial: bool) {
        self.controls += 1;
        self.restricted_controls += u64::from(decision != Decision::Allow);
        self.unresolved_controls += u64::from(partial);
    }

    pub fn add(&mut self, pair: (Decision, Decision), partial: bool, elapsed: Duration) {
        use Decision::*;
        let bucket = match pair {
            (Allow, Ask) => &mut self.allow_to_ask,
            (Allow, Deny) => &mut self.allow_to_deny,
            (Ask, Deny) => &mut self.ask_to_deny,
            (a, b) if a == b => &mut self.unchanged,
            _ => &mut self.weaker,
        };
        *bucket += 1;
        self.compared += 1;
        self.unresolved += u64::from(partial);
        self.shadow_over_20ms += u64::from(elapsed > Duration::from_millis(20));
    }
}
