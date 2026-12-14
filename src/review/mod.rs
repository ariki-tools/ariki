//! Agentic review, routed by risk: spend model tokens only where static analysis is blind.
//!
//! risk < risk_fast: static gates only · risk < risk_deep: one agent, fast model ·
//! otherwise a panel: every configured agent, deep model, in parallel. The calls a change left
//! behind (`reach`) add to the risk and reach the reviewers. Answers are kept
//! under .git/ariki/reviews/<timestamp>/.

mod panel;
mod reach;
mod risk;

pub use panel::{command, severities};
pub use risk::{Risk, assess};

use crate::adapters::Agent;
use crate::config::Config;
use crate::util::which;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub enum Tier {
    None,
    Fast,
    Panel,
}

fn header(risk: &Risk, tier: Tier) -> Vec<String> {
    let reasons = risk.reasons.iter().map(|r| format!("  · {r}"));
    std::iter::once(format!("ariki review: risk {}/100 → {tier:?}", risk.score))
        .chain(reasons)
        .collect()
}

/// The installed agents among those wanted; a fast review asks only the first.
fn reviewers(cfg: &Config, agents: Option<Vec<Agent>>, tier: Tier) -> Vec<Agent> {
    let configured = || {
        cfg.review
            .agents
            .iter()
            .filter_map(|a| Agent::parse(a))
            .collect()
    };
    let mut found: Vec<Agent> = agents
        .unwrap_or_else(configured)
        .into_iter()
        .filter(|a| which(a.binary()))
        .collect();
    if tier == Tier::Fast {
        found.truncate(1);
    }
    found
}

/// (passes, report). Passes unless a finding reaches `review.block_on`.
pub fn run_review(
    root: &Path,
    base: &str,
    cfg: &Config,
    tier: Option<Tier>,
    agents: Option<Vec<Agent>>,
) -> (bool, String) {
    let (risk, diff, context) = assess(root, base, &cfg.review, cfg.checks.graph);
    let tier = tier.unwrap_or(risk.tier);
    let mut report = header(&risk, tier);
    let agents = reviewers(cfg, agents, tier);
    let skip = match () {
        _ if tier == Tier::None || diff.trim().is_empty() => {
            Some("static gates are enough for this change")
        }
        _ if agents.is_empty() => Some("no agent CLI installed among review.agents; skipped"),
        _ => None,
    };
    if let Some(why) = skip {
        report.push(format!("  {why}"));
        return (true, report.join("\n"));
    }
    let (passes, lines) = panel::review(root, &agents, tier, &panel::prompt(&context, &diff), cfg);
    report.extend(lines);
    (passes, report.join("\n"))
}
