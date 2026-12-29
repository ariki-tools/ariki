//! Offline only. No stdin, profiles, command execution or hook registration.
#[path = "observe/input.rs"]
mod input;
#[path = "observe/metrics.rs"]
mod metrics;
#[path = "observe/session.rs"]
mod session;

use ariki::{
    adapters::{Agent, parse},
    config::Config,
};
use serde_json::{Value, json};
use session::Session;
use std::collections::BTreeMap;

fn policy() -> Config {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^inspect$".into()];
    cfg
}

fn summary() -> Value {
    let cfg = policy();
    let lines = input::samples();
    let mut agents = BTreeMap::new();
    for agent in Agent::ALL {
        let mut session = Session::new(agent);
        for (line, negative) in &lines {
            let event = parse(agent, &input::event(agent, line));
            session.pre_tool(&event, &cfg, *negative);
        }
        agents.insert(agent.name(), session.totals);
    }
    json!({"schema":1, "source":"synthetic", "agents":agents})
}

fn main() {
    println!("{}", summary());
}

#[cfg(test)]
#[path = "observe/tests.rs"]
mod tests;
