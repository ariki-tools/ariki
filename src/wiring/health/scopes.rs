//! A dispatch proves that Ariki ran. It does not identify the launcher.
use super::{Agent, History, Value, events, evidence, external, registration};

fn scope(project: &str, user: &str, installed: bool, observed: bool) -> Option<String> {
    let label = match (project, user, installed, observed) {
        ("missing", "missing", false, false) => return None,
        ("missing", "missing", false, true) => {
            "observed without a direct registration (check wrappers)".into()
        }
        ("missing", "missing", true, _) => "missing".into(),
        ("missing", state, true, _) => format!("missing in project, user {state}"),
        ("missing", state, false, _) => format!("user {state}"),
        (state, "missing", _, _) => state.into(),
        _ => format!("possible overlap (project {project}, user {user})"),
    };
    Some(label)
}

fn issue(project: &str, user: &str, installed: bool) -> bool {
    if [project, user]
        .iter()
        .any(|s| s.starts_with("invalid ") || s.starts_with("ambiguous "))
    {
        return true;
    }
    match (project, user) {
        ("duplicate", _) | (_, "duplicate") => true,
        ("missing", _) => installed,
        _ => false,
    }
}

pub(super) fn inspect(
    agent: Agent,
    local: &Value,
    user: &Value,
    history: Option<&History>,
) -> bool {
    let installed = external::has_ariki(local);
    let mut problem = false;
    for (pointer, event, group) in events(agent) {
        let project = registration(local, &pointer, &group);
        let global = registration(user, &pointer, &group);
        let (activity, observed) = evidence(history, agent, &event);
        if let Some(label) = scope(project, global, installed, observed) {
            println!(
                "  {} · {event}: {label} · {activity}",
                super::report::label(&event)
            );
        }
        problem |= issue(project, global, installed);
    }
    problem
}
