use super::*;
use ariki::{adapters::Kind, guard::Decision, hooks::decide};
use std::time::Duration;

#[test]
fn every_reply_and_rule_stays_original() {
    let cfg = policy();
    for agent in Agent::ALL {
        let mut session = Session::new(agent);
        for (line, negative) in input::samples() {
            let event = parse(agent, &input::event(agent, &line));
            let expected = decide(agent, Kind::PreTool, &event, None, &cfg);
            let guard = ariki::guard::check_command(&line, &cfg);
            assert_eq!(expected.decision, guard.decision.as_str());
            assert_eq!(expected.rule, guard.rule);
            let actual = session.pre_tool(&event, &cfg, negative);
            assert_eq!(actual.decision, expected.decision);
            assert_eq!(actual.rule, expected.rule);
            assert_eq!(actual.answer, expected.answer);
        }
    }
}

#[test]
fn report_contains_only_the_documented_counters() {
    let mut report = summary();
    for agent in Agent::ALL {
        let counts = &mut report["agents"][agent.name()];
        assert!(counts["shadow_over_20ms"].as_u64().unwrap() <= 28);
        counts["shadow_over_20ms"] = json!(0);
        assert_eq!(
            counts,
            &json!({
                "compared":28,"controls":18,"restricted_controls":0,"unresolved_controls":0,
                "unchanged":24,"allow_to_ask":0,"allow_to_deny":3,"ask_to_deny":1,
                "weaker":0,"unresolved":6,"unmeasured":0,"shadow_over_20ms":0
            })
        );
    }
    assert_eq!(report["agents"].as_object().unwrap().len(), 4);
    assert_eq!(report.as_object().unwrap().len(), 3);
    assert_eq!(report["schema"], 1);
    assert_eq!(report["source"], "synthetic");
}

#[test]
fn oversized_and_empty_inputs_are_not_successes() {
    let mut session = Session::new(Agent::Claude);
    let mut cfg = policy();
    cfg.guard.extra_deny = vec!["^private_marker".into()];
    let long = format!("private_marker{}", "x".repeat(4096));
    for line in ["", long.as_str()] {
        let event = parse(Agent::Claude, &input::event(Agent::Claude, line));
        let result = session.pre_tool(&event, &cfg, false);
        assert_eq!(
            result.decision,
            if line.is_empty() { "allow" } else { "deny" }
        );
    }
    assert_eq!(session.totals.unmeasured, 2);
    assert_eq!(session.totals.compared, 0);
    assert!(
        !serde_json::to_string(&session.totals)
            .unwrap()
            .contains("private_marker")
    );
}

#[test]
fn track_regressions_and_timing_independently() {
    use Decision::*;
    let mut totals = metrics::Totals::default();
    let limit = Duration::from_millis(20);
    totals.add((Allow, Ask), false, limit);
    totals.add((Deny, Ask), true, limit + Duration::from_nanos(1));
    totals.control(Ask, true);
    assert_eq!(totals.shadow_over_20ms, 1);
    assert_eq!(totals.weaker, 1);
    assert_eq!(totals.allow_to_ask, 1);
    assert_eq!(totals.restricted_controls, 1);
    assert_eq!(totals.unresolved_controls, 1);
}
