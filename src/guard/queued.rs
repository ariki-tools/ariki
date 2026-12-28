//! Inspect literal queue invocations without evaluating shell input.
use super::{Config, Verdict, extra_rule, one_segment, re, shell};
use regex::Regex;
use std::sync::LazyLock;

static PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r#"^(?:(?:env|command|exec|time|[A-Za-z_]\w*=\S+)\s+)*"#,
        r#"['"]?(?:[^\s'"]*/)?ariki['"]?\s+['"]?run['"]?\s+"#,
        r#"['"]?--resource['"]?(?:=|\s+)['"]?tests['"]?\s+['"]?--['"]?\s+"#
    ))
});

/// Only these exact prefixes can precede a read-only Git configuration query.
/// Never discard assignments or other segments when checking for hook tampering.
pub(super) fn literal_child(command: &str) -> &str {
    command
        .strip_prefix("ariki run --resource tests -- ")
        .or_else(|| command.strip_prefix("ariki run --resource=tests -- "))
        .unwrap_or(command)
}

fn child(line: &str) -> Option<&str> {
    let prefix = PREFIX.find(line)?;
    Some(&line[prefix.end()..])
}

fn program(line: &str) -> String {
    let end = line.find(char::is_whitespace).unwrap_or(line.len());
    let executable = line[..end].trim_matches(['\'', '"']);
    let name = executable.rsplit('/').next().unwrap_or(executable);
    format!("{name}{}", &line[end..])
}

fn inspect(line: &str, cfg: &Config) -> Option<Verdict> {
    let normalized = program(line);
    extra_rule(line, cfg)
        .or_else(|| extra_rule(&normalized, cfg))
        .into_iter()
        .chain(one_segment(line, &normalized, cfg))
        .chain(shell::whole_line(line, cfg))
        .max_by_key(|v| v.decision)
}

pub(super) fn check(seg: &str, cfg: &Config) -> Option<Verdict> {
    std::iter::successors(child(seg), |line| child(line))
        .filter_map(|line| inspect(line, cfg))
        .max_by_key(|v| v.decision)
}
