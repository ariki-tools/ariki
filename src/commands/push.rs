//! Verify the outgoing refs match the checkout used by a required scanner.
use super::git_cmd::agentic_review;
use super::stdin_text;
use ariki::{checks::Findings, config::Config, gates};
use std::path::Path;

fn covers_push(root: &Path, lines: &[String]) -> bool {
    let head = ariki::util::git(&["rev-parse", "HEAD"], root);
    lines.iter().all(|line| targets_head(line, &head))
}

fn targets_head(line: &str, head: &str) -> bool {
    let fields: Vec<_> = line.split_whitespace().collect();
    let [_, sha, _, _] = fields.as_slice() else {
        return false;
    };
    let deleted = "0".repeat(head.len());
    !head.is_empty() && [head, deleted.as_str()].contains(sha)
}

pub(super) fn git_pre_push(root: &Path, cfg: &Config) -> (Findings, String) {
    let lines: Vec<String> = stdin_text().lines().map(String::from).collect();
    let base = gates::push_base(root, &lines);
    if cfg.checks.required_sast.is_some() && !covers_push(root, &lines) {
        let mut res = Findings::default();
        res.fail("Required scan covers HEAD only. Check out the revision you want to push and push it separately.".into());
        return (res, "push".into());
    }
    let mut res = gates::pre_push(root, cfg, &base);
    agentic_review(root, cfg, &base, &mut res);
    (res, format!("push (base {base:.10})"))
}

#[cfg(test)]
#[path = "push_test.rs"]
mod tests;
