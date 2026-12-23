use super::*;

#[test]
fn tail_keeps_the_end() {
    assert_eq!(tail("a\nb\nc", 2), "b\nc");
    assert_eq!(tail("a", 5), "a");
}

#[test]
fn every_gate_can_be_switched_off() {
    let mut g = Config::default().gate;
    let labels = |g: &Gate| {
        kimun_gates(g, "main", "main")
            .into_iter()
            .map(|(l, _)| l)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(&g),
        ["score", "dups", "infra", "docs refs", "docs context"]
    );
    g.progressive_duplication = true;
    assert_eq!(labels(&g), ["score", "infra", "docs refs", "docs context"]);
    g.progressive_duplication = false;
    g.infra_fail_on.clear();
    g.dead_doc_refs = false;
    g.context_max_tokens = 0;
    assert_eq!(labels(&g), ["score", "dups"]);
}

#[test]
fn the_push_gate_judges_changed_files_unless_told_otherwise() {
    let mut g = Config::default().gate;
    let score = |g: &Gate| kimun_gates(g, "main", "main")[0].1.join(" ");
    assert!(score(&g).contains("--gate-scope changed --gate-tolerance 0.5"));
    g.push_scope = "project".into();
    assert!(score(&g).contains("--gate-scope project --gate-tolerance 0.01"));
}

#[test]
fn an_unknown_push_scope_is_changed() {
    let mut g = Config::default().gate;
    g.push_scope = "Project".into();
    let args = kimun_gates(&g, "main", "main")[0].1.join(" ");
    assert!(args.contains("--gate-scope changed --gate-tolerance 0.5"));
}

#[test]
fn the_fork_only_changes_the_score_range() {
    let g = Config::default().gate;
    for (label, args) in kimun_gates(&g, "target", "fork") {
        match label {
            "score" => assert!(args.contains(&"fork".to_string())),
            "infra" | "docs refs" => assert!(args.contains(&"target".to_string())),
            _ => assert!(!args.contains(&"fork".to_string())),
        }
    }
}
