use super::*;

#[test]
fn aggregates_blocks_rules_and_latency() {
    let row = |d: &str, r: &str, ms| {
        (
            "claude".to_string(),
            "pre-tool".to_string(),
            d.to_string(),
            r.to_string(),
            ms,
        )
    };
    let (events, rules) = aggregate(vec![
        row("allow", "", 10),
        row("deny", "guard.no-verify", 30),
        row("allow", "", 20),
    ]);
    let e = &events["claude:pre-tool"];
    assert_eq!((e.count, e.blocked, e.p50_ms, e.p95_ms), (3, 1, 20, 30));
    assert_eq!(rules, vec![("guard.no-verify".to_string(), 1)]);
}

#[test]
fn runs_without_a_duration_count_but_do_not_lower_latency() {
    let row = |ms| {
        let text = ["git", "pre-commit", "ok", "git.pre-commit"].map(String::from);
        let [agent, event, decision, rule] = text;
        (agent, event, decision, rule, ms)
    };
    let (events, _) = aggregate(vec![row(0), row(0), row(0), row(300)]);
    let e = &events["git:pre-commit"];
    assert_eq!((e.count, e.p50_ms, e.p95_ms), (4, 300, 300));
    let (events, _) = aggregate(vec![row(0)]);
    assert_eq!(events["git:pre-commit"].p50_ms, 0);
}
