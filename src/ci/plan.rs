//! What the local CI runs: the health gates, the secrets of the shipped commits, the
//! project's lint and tests, and the extra steps of `[ci] steps`.

use crate::config::Config;

pub(super) enum Check {
    Secrets(String),
    Command(String),
}

fn secrets(cfg: &Config, base: &str, head: &str) -> Option<(String, Check)> {
    cfg.checks
        .secrets
        .then(|| ("secrets".into(), Check::Secrets(format!("{base}..{head}"))))
}

// A missing command still needs a useful label in the human report.
fn extra_name(index: usize, cmd: &str) -> String {
    if cmd.trim().is_empty() {
        format!("ci.steps[{index}]")
    } else {
        cmd.to_owned()
    }
}

pub(super) fn plan(cfg: &Config, base: &str, head: &str) -> Vec<(String, Check)> {
    let mut steps = Vec::new();
    steps.extend(secrets(cfg, base, head));
    let commands = [("lint", &cfg.checks.lint), ("test", &cfg.checks.test)];
    for (name, cmd) in commands.into_iter().filter(|(_, c)| !c.trim().is_empty()) {
        steps.push((name.into(), Check::Command(cmd.clone())));
    }
    for (index, cmd) in cfg.ci.steps.iter().enumerate() {
        steps.push((extra_name(index, cmd), Check::Command(cmd.clone())));
    }
    steps
}
