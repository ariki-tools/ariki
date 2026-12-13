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
