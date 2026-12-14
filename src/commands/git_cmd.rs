//! `ariki git <event>`: what git's named hooks run (stage, commit message, push, and after a
//! commit the indexes, in the background).

use super::{code, load, root, stdin_text};
use ariki::checks::Findings;
use ariki::config::Config;
use ariki::gates;
use ariki::review::{self, Tier};
use ariki::telemetry::{self, Record};
use std::path::{Path, PathBuf};

/// The agentic review after the push gates pass, when the configuration asks for it.
fn agentic_review(root: &Path, cfg: &Config, base: &str, res: &mut Findings) {
    if !res.ok() || cfg.review.mode == "never" {
        return;
    }
    let tier = (cfg.review.mode == "always").then_some(Tier::Fast);
    let (ok, report) = review::run_review(root, base, cfg, tier, None);
    eprintln!("{report}");
    if !ok {
        let why = format!(
            "agentic review found {} issues (see above)",
            cfg.review.block_on
        );
        res.fail(why);
    }
}

pub(crate) fn git_pre_push(root: &Path, cfg: &Config) -> (Findings, String) {
    let lines: Vec<String> = stdin_text().lines().map(String::from).collect();
    let base = gates::push_base(root, &lines);
    let mut res = gates::pre_push(root, cfg, &base);
    agentic_review(root, cfg, &base, &mut res);
    (res, format!("push (base {})", &base[..base.len().min(10)]))
}

fn commit_message(root: &Path, rest: &[String]) -> String {
    let default = || root.join(".git/COMMIT_EDITMSG");
    let file = rest.first().map_or_else(default, PathBuf::from);
    std::fs::read_to_string(file).unwrap_or_default()
}

/// The gate for a git event: its findings and its name, or None for events ariki ignores.
fn git_gate(event: &str, root: &Path, cfg: &Config, rest: &[String]) -> Option<(Findings, String)> {
    Some(match event {
        "pre-commit" => (gates::pre_commit(root, cfg), "stage".into()),
        "commit-msg" => (
            gates::commit_msg(&commit_message(root, rest), cfg),
            "commit-msg".into(),
        ),
        "pre-push" => git_pre_push(root, cfg),
        "post-commit" => {
            ariki::index::in_background(root, cfg);
            return None;
        }
        _ => return None,
    })
}

fn record_git(root: &Path, cfg: &Config, event: &str, res: &Findings) {
    let repo = root.to_string_lossy();
    let rule = format!("git.{event}");
    let detail = res.problems.join("\n");
    let record = Record {
        agent: "git",
        event,
        repo: &repo,
        decision: if res.ok() { "ok" } else { "fail" },
        rule: &rule,
        detail: &detail,
        ..Record::default()
    };
    telemetry::record(&record, cfg.telemetry.enabled);
}

pub(crate) fn cmd_git(event: &str, rest: &[String]) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let Some((res, name)) = git_gate(event, &root, &cfg, rest) else {
        return Ok(0);
    };
    if !res.problems.is_empty() || !res.notes.is_empty() {
        eprintln!("{}", gates::render(&name, &res, 40));
    }
    record_git(&root, &cfg, event, &res);
    Ok(code(res.ok()))
}
