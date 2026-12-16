//! What the local CI runs: the health gates, the secrets of the shipped commits, the
//! project's lint and tests, and the extra steps of `[ci] steps`.

use crate::config::Config;
use crate::util::which;

pub(super) enum Check {
    Health(String),
    Secrets(String),
    Command(String),
}

pub(super) fn secrets(cfg: &Config, base: &str, head: &str) -> Option<(String, Check)> {
    (cfg.checks.secrets && which("gitleaks"))
        .then(|| ("secrets".into(), Check::Secrets(format!("{base}..{head}"))))
}

pub(super) fn plan(cfg: &Config, base: &str, head: &str) -> Vec<(String, Check)> {
    let mut steps = Vec::new();
    steps.extend(secrets(cfg, base, head));
    let commands = [("lint", &cfg.checks.lint), ("test", &cfg.checks.test)];
    for (name, cmd) in commands.into_iter().filter(|(_, c)| !c.is_empty()) {
        steps.push((name.into(), Check::Command(cmd.clone())));
    }
    let extra = cfg.ci.steps.iter();
    steps.extend(extra.map(|cmd| (cmd.clone(), Check::Command(cmd.clone()))));
    steps
}
