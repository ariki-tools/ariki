use super::*;

#[test]
fn each_rule_has_a_unique_code_and_a_next_action() {
    let mut covered = std::collections::HashSet::new();
    for rule in RULES {
        let code = rule.code;
        let verdict = explain(code).unwrap();
        assert!(covered.insert(code));
        let json = verdict.diagnostic();
        assert_eq!(json["code"], code);
        assert_eq!(json["retryable"], false);
        if rule.decision == Decision::Ask {
            assert_eq!(json["requires_human"], true);
        }
        assert!(json["next_action"].is_string() && json["guidance"].is_string());
    }
    assert_eq!(covered.len(), 13);
}
