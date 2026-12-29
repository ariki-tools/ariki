//! Shell rules: catastrophes are refused, destructive commands and secrets need a human.

use super::{Decision, Verdict, catalog, re};
use crate::config::Config;
use regex::Regex;
use std::sync::LazyLock;

static PIPE_TO_SHELL: LazyLock<Regex> =
    LazyLock::new(|| re(r"\b(curl|wget)\b[^|;&]*\|\s*(sudo\s+)?(ba|z|da|k)?sh\b"));
static READER: LazyLock<Regex> = LazyLock::new(|| {
    re(r"\b(cat|less|more|head|tail|bat|grep|rg|cp|scp|curl|base64|xxd|strings|open)\b")
});

type Rule = (Regex, catalog::Rule);

static DESTRUCTIVE: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    let discard = r"^git\s+(reset\s+--hard|clean\s+-[a-zA-Z]*f|checkout\s+--\s+\.|restore\s+(--\S+\s+)*\.(\s|$)|stash\s+(drop|clear))";
    let system = r"\b(chmod\s+(-R\s+)?777|mkfs\.|dd\s+if=.*\s+of=/dev/)";
    vec![
        (
            re(
                r"(?i)(\bariki\b.*--(approve|forget)-commands\b|/\.ariki-command-approvals\b|\.ariki-command-approvals/)",
            ),
            catalog::COMMAND_APPROVAL,
        ),
        (re(discard), catalog::DISCARD_WORK),
        (re(r"^(sudo|doas)\s"), catalog::SUDO),
        (re(system), catalog::SYSTEM),
    ]
});

const PRECIOUS: &[&str] = &[
    "/", "/*", "~", "~/", "~/*", "$HOME", "$HOME/", "${HOME}", ".git", ".git/", "*", ".", "./",
    "..", "../",
];

const SECRET_PATHS: &[&str] = &[
    ".aws/credentials",
    ".npmrc",
    ".pypirc",
    ".netrc",
    ".git-credentials",
    ".docker/config.json",
    ".kube/config",
    "credentials.json",
];

const SAFE_ENV_SUFFIXES: &[&str] = &[".example", ".sample", ".template", ".dist"];

fn recursive_flag(token: &str) -> bool {
    token == "--recursive"
        || (token.starts_with('-') && !token.starts_with("--") && token.contains(['r', 'R']))
}

pub(super) fn rm_precious(seg: &str) -> Option<Verdict> {
    let tokens: Vec<&str> = seg
        .split_whitespace()
        .skip_while(|t| matches!(*t, "sudo" | "doas"))
        .collect();
    let (first, args) = tokens.split_first()?;
    let precious = args
        .iter()
        .map(|t| t.trim_matches(['\'', '"']))
        .any(|t| PRECIOUS.contains(&t));
    let refuse = *first == "rm" && args.iter().any(|t| recursive_flag(t)) && precious;
    refuse.then(|| catalog::RM_ROOT.verdict())
}

pub(super) fn destructive(seg: &str, cfg: &Config) -> Option<Verdict> {
    let enabled = |r: &&Rule| r.1.decision == Decision::Deny || cfg.guard.ask_destructive;
    let (_, rule) = DESTRUCTIVE
        .iter()
        .filter(enabled)
        .find(|r| r.0.is_match(seg))?;
    Some(rule.verdict())
}

fn env_file(name: &str) -> bool {
    let dotted = name.starts_with(".env.") && !SAFE_ENV_SUFFIXES.iter().any(|s| name.ends_with(s));
    name == ".env" || dotted
}

fn private_key(name: &str) -> bool {
    ["id_rsa", "id_ed25519", "id_ecdsa"]
        .iter()
        .any(|k| name.starts_with(k))
        && !name.ends_with(".pub")
}

/// A path whose contents are credentials: `.env` (not `.env.example`), keys, cloud configs.
pub fn is_secret_path(token: &str) -> bool {
    let token = token.trim_matches(['\'', '"']);
    let name = token.rsplit('/').next().unwrap_or(token);
    let service_account = name.starts_with("service-account") && name.ends_with(".json");
    env_file(name)
        || private_key(name)
        || service_account
        || SECRET_PATHS.iter().any(|p| token.ends_with(p))
}

/// Rules that read the whole line, pipes included.
pub(super) fn whole_line(command: &str, cfg: &Config) -> Option<Verdict> {
    if PIPE_TO_SHELL.is_match(command) {
        return Some(catalog::PIPE_TO_SHELL.verdict());
    }
    let reads_secret = READER.is_match(command) && command.split_whitespace().any(is_secret_path);
    (cfg.guard.ask_secrets && reads_secret).then(|| catalog::SECRET_READ.verdict())
}
