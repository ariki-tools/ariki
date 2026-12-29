use super::metrics::Totals;
use ariki::{
    adapters::{Agent, Event, Kind},
    config::Config,
    guard::Decision,
    hooks::{Outcome, decide},
};
use shell_visitor_experiment::shadow;
use std::time::Instant;

pub struct Session {
    agent: Agent,
    pub totals: Totals,
}

impl Session {
    pub fn new(agent: Agent) -> Self {
        Self {
            agent,
            totals: Totals::default(),
        }
    }

    pub fn pre_tool(&mut self, event: &Event, cfg: &Config, negative: bool) -> Outcome {
        let original = decide(self.agent, Kind::PreTool, event, None, cfg);
        let Some(before) = baseline(&original, &event.command) else {
            self.totals.unmeasured += 1;
            return original;
        };
        let start = Instant::now();
        let candidate = shadow(&event.command, cfg);
        if negative {
            self.totals
                .control(candidate.verdict.decision, candidate.unresolved);
        }
        self.totals.add(
            (before, candidate.verdict.decision),
            candidate.unresolved,
            start.elapsed(),
        );
        original
    }
}

fn baseline(original: &Outcome, command: &str) -> Option<Decision> {
    if command.is_empty() || command.len() > 4096 {
        return None;
    }
    match original.decision.as_str() {
        "allow" => Some(Decision::Allow),
        "ask" => Some(Decision::Ask),
        "deny" => Some(Decision::Deny),
        _ => None,
    }
}
