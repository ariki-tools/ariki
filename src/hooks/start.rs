//! Review Git hooks before starting any automatic session work.
use super::{Agent, Config, Event, Kind, Outcome, Path, adapters, cap};
use crate::{briefing, session, util::spawn_background};

pub(super) fn dispatch(
    agent: Agent,
    kind: Kind,
    ev: &Event,
    root: Option<&Path>,
    cfg: &Config,
    valid: bool,
) -> Outcome {
    use crate::install::hook_review::{NOTICE, needs_review};
    if !matches!(kind, Kind::SessionStart | Kind::Baseline) {
        return super::decide(agent, kind, ev, root, cfg);
    }
    if root.is_some_and(needs_review) {
        eprintln!("{NOTICE}");
        let answer = adapters::answer_feedback(agent, kind, &cap(NOTICE, 1));
        return Outcome::new(answer, "warn", "git.hook-review");
    }
    if valid {
        crate::updates::schedule();
    }
    super::decide(agent, kind, ev, root, cfg)
}

pub(super) fn on_session_start(agent: Agent, ev: &Event, root: &Path, cfg: &Config) -> Outcome {
    session::record_baseline(root, &ev.session);
    if cfg.worktree.sync_on_start {
        spawn_background(&["wt", "sync-base"], root);
    }
    crate::index::in_background(root, cfg);
    if !cfg.hooks.session_context {
        return Outcome::skip("");
    }
    Outcome::new(
        adapters::answer_feedback(
            agent,
            Kind::SessionStart,
            &briefing::session_context(root, cfg),
        ),
        "context",
        "",
    )
}

pub(super) fn on_baseline(root: &Path, ev: &Event) -> Outcome {
    if session::ensure_baseline(root, &ev.session) {
        Outcome::new(None, "ok", "")
    } else {
        Outcome::skip("could not record session baseline")
    }
}
