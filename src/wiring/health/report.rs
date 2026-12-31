//! Keep local evidence and the synthetic adapter result separate.
use super::{Agent, History, Path};
use crate::{adapters, config, telemetry::activity};
pub(super) fn evidence(history: Option<&History>, agent: Agent, event: &str) -> (String, bool) {
    let Some(history) = history else {
        return ("history unavailable".into(), false);
    };
    let key = (agent.name().to_owned(), event.to_owned());
    let Some(hit) = history.get(&key) else {
        return ("not observed".into(), false);
    };
    (
        format!(
            "{} calls, {} invalid inputs, {} policy blocks, {} edit check failures, last {}s ago, max {}ms",
            hit.calls, hit.errors, hit.blocked, hit.findings, hit.age, hit.longest
        ),
        true,
    )
}

pub(super) fn history(root: &Path) -> Result<Option<History>, String> {
    let enabled = config::load(Some(root))?.telemetry.enabled;
    let history = enabled.then(|| activity::recent(root).ok()).flatten();
    println!(
        "Ariki hook health · adapter self-test and local dispatches in this checkout (7 days)"
    );
    if !enabled {
        println!("Telemetry disabled")
    } else if history.is_none() {
        println!(
            "Cannot read local history. Run ariki stats to check local storage and upgrade eligible file permissions."
        )
    }
    Ok(history)
}

pub(super) fn probe_agent(agent: Agent) -> bool {
    let probe = adapters::probe(agent);
    println!(
        "{} · simulated pre-tool {}",
        agent.name(),
        if probe { "passed" } else { "FAILED" }
    );
    probe
}

pub(super) fn label(event: &str) -> &'static str {
    match event {
        "session-start" => "Session checks",
        "baseline" => "Session baseline",
        "pre-tool" => "Command safety",
        "post-edit" => "Edit checks",
        "stop" => "Final quality checks",
        _ => "Hook",
    }
}
