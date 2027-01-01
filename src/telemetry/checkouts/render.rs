//! Render the same counts as JSON without including the source paths.
use super::{Checkout, CheckoutStats, Decisions, Durations};

pub fn render_checkouts(stats: &CheckoutStats) -> String {
    let mut text = format!(
        "Recorded events per checkout over the last {} days",
        stats.days
    );
    for checkout in &stats.checkouts {
        text.push_str(&summary(checkout));
    }
    text
}

fn summary(c: &Checkout) -> String {
    format!(
        "\n\n{}: {} events (Git {}, agents {}, other {})\n  Decisions: {}\n  Duration: {}",
        c.alias,
        c.events,
        c.git_events,
        c.agent_events,
        c.other_events,
        decisions(&c.decisions),
        duration(&c.duration_ms)
    )
}

fn decisions(d: &Decisions) -> String {
    format!(
        "allow {}, ask {}, deny {}, block {}, ok {}, fail {}, skip {}, gave up {}, other {}",
        d.allow, d.ask, d.deny, d.block, d.ok, d.fail, d.skip, d.gave_up, d.other
    )
}

fn duration(ms: &Durations) -> String {
    match (ms.p50, ms.p95) {
        (Some(p50), Some(p95)) => format!("({} samples): p50 {p50} ms, p95 {p95} ms", ms.n),
        _ => "no positive samples".into(),
    }
}
