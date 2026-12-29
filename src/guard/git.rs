//! Git rules: never skip the hooks, never rewrite shared history.

use super::{Verdict, catalog, re};
use crate::config::Config;
use regex::Regex;
use std::sync::LazyLock;

static QUOTED: LazyLock<Regex> = LazyLock::new(|| re(r#""[^"]*"|'[^']*'"#));
static SHORT_N: LazyLock<Regex> = LazyLock::new(|| re(r"(^|\s)-[a-zA-Z]*n[a-zA-Z]*(\s|$)"));
static TAMPER: LazyLock<Regex> =
    LazyLock::new(|| re(r"core\.hooksPath|HUSKY=0|ARIKI_SKIP|LEFTHOOK=0|SKIP_HOOKS"));
static FORCE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(^|\s)(--force|-[a-zA-Z]*f[a-zA-Z]*)(\s|$)|\s\+\S"));

/// A git subcommand and its arguments.
pub(super) type Sub = Option<(String, String)>;

fn strip_quoted(text: &str) -> String {
    QUOTED.replace_all(text, "''").into_owned()
}

fn takes_value(option: &str) -> bool {
    matches!(option, "-c" | "-C" | "--git-dir" | "--work-tree")
}

/// `("commit", "-m x")` for `git -c a=b commit -m x`; None when the command is not git.
pub(super) fn subcommand(seg: &str) -> Sub {
    let mut tokens = seg
        .split_whitespace()
        .skip_while(|t| t.contains('=') && !t.starts_with('-'));
    if tokens.next()? != "git" {
        return None;
    }
    let name = next_subcommand(&mut tokens)?;
    Some((name.to_string(), tokens.collect::<Vec<_>>().join(" ")))
}

fn next_subcommand<'a>(tokens: &mut impl Iterator<Item = &'a str>) -> Option<&'a str> {
    loop {
        let token = tokens.next()?;
        if !token.starts_with('-') {
            return Some(token);
        }
        if takes_value(token) {
            tokens.next()?;
        }
    }
}

pub(super) fn no_verify(command: &str, seg: &str, sub: &Sub) -> Option<Verdict> {
    if matches!(
        super::queued::literal_child(command.trim()),
        "git config --get core.hooksPath"
            | "git config --global --get core.hooksPath"
            | "git config --local --get core.hooksPath"
    ) {
        return None;
    }
    if TAMPER.is_match(command) {
        return Some(catalog::HOOKS_TAMPER.verdict());
    }
    let (name, args) = sub.as_ref()?;
    let short_n = name == "commit" && SHORT_N.is_match(&strip_quoted(args));
    if !seg.contains("--no-verify") && !short_n {
        return None;
    }
    Some(catalog::NO_VERIFY.verdict())
}

fn targets_protected(args: &str, cfg: &Config) -> bool {
    let words = args.split(|c: char| c.is_whitespace() || c == ':' || c == '/');
    words
        .into_iter()
        .any(|t| cfg.guard.protected_branches.iter().any(|b| b == t))
}

pub(super) fn force_push(sub: &Sub, cfg: &Config) -> Option<Verdict> {
    let args = strip_quoted(&sub.as_ref().filter(|(name, _)| name == "push")?.1);
    let lease = args.contains("--force-with-lease") || args.contains("--force-if-includes");
    let forced = FORCE.is_match(&format!(" {args}"));
    let protected = targets_protected(&args, cfg);
    if forced && !lease && cfg.guard.block_force_push {
        return Some(catalog::FORCE_PUSH.verdict());
    }
    if (forced || lease) && protected {
        return Some(catalog::FORCE_PUSH_PROTECTED.verdict());
    }
    let ask = protected && cfg.guard.block_push_to_protected;
    ask.then(|| catalog::PUSH_PROTECTED.verdict())
}
