//! Git rules: never skip the hooks, never rewrite shared history.

use super::{Decision, Verdict, re};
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
    let rest: Vec<&str> = tokens.collect();
    let mut i = 0;
    while rest.get(i).is_some_and(|t| t.starts_with('-')) {
        i += if takes_value(rest[i]) { 2 } else { 1 };
    }
    Some((rest.get(i)?.to_string(), rest.get(i + 1..)?.join(" ")))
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
        return Verdict::deny(
            "guard.hooks-tamper",
            "Do not disable or redirect git hooks; they are the quality gate.",
        );
    }
    let (name, args) = sub.as_ref()?;
    let short_n = name == "commit" && SHORT_N.is_match(&strip_quoted(args));
    if !seg.contains("--no-verify") && !short_n {
        return None;
    }
    Verdict::deny(
        "guard.no-verify",
        "Quality gates are mandatory: do not skip the hooks (--no-verify, commit -n). \
         Fix what the hook reports, then commit again.",
    )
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
        return Verdict::deny(
            "guard.force-push",
            "Force push rewrites shared history. Use --force-with-lease on your own branch, or ask the user.",
        );
    }
    if (forced || lease) && protected {
        return Verdict::deny(
            "guard.force-push-protected",
            "Never rewrite a protected branch.",
        );
    }
    let ask = protected && cfg.guard.block_push_to_protected;
    ask.then(|| {
        Verdict::new(
            Decision::Ask,
            "guard.push-protected",
            "Pushing straight to a protected branch: open a pull request instead?",
        )
    })
}
