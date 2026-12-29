use super::{SimpleCommand, Visitor, Word, literals::literal_name};
use ariki::{
    config::Config,
    guard::{self, Decision},
};

/// Offline measurement only. An unchanged decision says nothing about coverage.
pub struct Observation {
    pub decision: Decision,
    pub unresolved: bool,
}

/// Only revisit literal, zero-argument commands without prefixes or redirects.
/// Preserve the original input for every whole-line rule.
pub fn shadow(input: &str, cfg: &Config) -> Observation {
    let baseline = guard::check_command(input, cfg).decision;
    let mut v = Visitor::default();
    let result = v.parse(input, 0, "command", 0);
    let decision = v
        .standalone
        .iter()
        .filter(|cmd| cmd.as_str() != input)
        .map(|cmd| guard::check_command(cmd, cfg).decision)
        .fold(baseline, Decision::max);
    Observation {
        decision,
        unresolved: result.is_err() || v.incomplete,
    }
}

#[cfg(test)]
fn check_command(input: &str, cfg: &Config) -> guard::Verdict {
    let original = guard::check_command(input, cfg);
    assert_eq!(
        shadow(input, cfg).decision,
        original.decision,
        "existing guard example changed"
    );
    original
}

#[cfg(test)]
#[path = "../../../src/guard/rules_test.rs"]
mod replay;

#[test]
fn incomplete_traversal_retains_the_baseline() {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^restricted".into()];
    for (line, expected) in [
        ("restricted; if (probe) then", Decision::Deny),
        ("sudo example; a | b | c", Decision::Ask),
        ("scan; $runner", Decision::Allow),
    ] {
        assert_eq!(guard::check_command(line, &cfg).decision, expected);
        let observed = shadow(line, &cfg);
        assert!(observed.unresolved);
        assert_eq!(observed.decision, expected);
    }
}

#[test]
fn only_literal_actions_add_a_denial() {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^inspect$".into()];
    for data in [
        "echo 'inspect'",
        "echo '$(inspect)'",
        "echo ok # inspect",
        "cat <<'END'\n$(inspect)\nEND\n",
        "unused() { inspect; }",
        "unused() { inspect && scan; }",
        "scan && inspect --help",
        "inspect > report",
    ] {
        assert_eq!(guard::check_command(data, &cfg).decision, Decision::Allow);
        assert_eq!(shadow(data, &cfg).decision, Decision::Allow);
    }
    let line = "sudo example; inspect";
    assert_eq!(guard::check_command(line, &cfg).decision, Decision::Ask);
    assert_eq!(shadow(line, &cfg).decision, Decision::Deny);
}

#[test]
fn comparison_is_independent_of_the_fixture_name() {
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^review$".into()];
    assert_eq!(shadow("scan && review", &cfg).decision, Decision::Deny);
    assert_eq!(
        shadow("scan && review later", &cfg).decision,
        Decision::Allow
    );
}

impl Visitor {
    pub(super) fn record_standalone(&mut self, cmd: &SimpleCommand, name: &Word) {
        if self.deferred || cmd.prefix.is_some() || cmd.suffix.is_some() {
            return;
        }
        if literal_name(&name.value) {
            self.standalone.push(name.value.clone())
        }
    }
}
