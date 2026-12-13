//! Commit messages: Conventional Commits, and a DCO sign-off when the project asks for it.

use crate::checks::Findings;
use crate::config::Config;
use regex::Regex;

const EXEMPT: [&str; 5] = ["Merge", "Revert", "fixup!", "squash!", "amend!"];

fn subject(message: &str) -> &str {
    message
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or("")
}

fn conventional(first: &str, cfg: &Config) -> Option<String> {
    let types = cfg.commit.types.join("|");
    let pattern = Regex::new(&format!(r"^({types})(\([\w./-]+\))?!?: \S")).ok()?;
    if !pattern.is_match(first) {
        return Some(format!(
            "commit message must follow Conventional Commits: `type(scope): summary` with type in {types}. Got: {first:?}"
        ));
    }
    let length = first.chars().count();
    (length > 100).then(|| format!("first line is {length} chars; keep it under 100"))
}

pub fn commit_msg(message: &str, cfg: &Config) -> Findings {
    let mut res = Findings::default();
    let first = subject(message);
    let exempt = EXEMPT.iter().any(|p| first.starts_with(p));
    if let Some(problem) = (cfg.commit.conventional && !exempt)
        .then(|| conventional(first, cfg))
        .flatten()
    {
        res.fail(problem);
    }
    let signed = message.lines().any(|l| l.starts_with("Signed-off-by: "));
    if cfg.commit.signoff && !signed {
        res.fail("missing `Signed-off-by:` (Developer Certificate of Origin): commit with `git commit -s`".into());
    }
    res
}

#[cfg(test)]
#[path = "commit_test.rs"]
mod tests;
