use super::*;
#[test]
fn input_budget() {
    for (n, expected) in [(4096, Ok(())), (4097, Err(Stop::Limit))] {
        let mut v = Visitor::default();
        let result = v.parse(&"a".repeat(n), 0, "command", 0);
        assert_eq!(result, expected);
    }
}

#[test]
fn nesting_budget() {
    for (depth, expected) in [(8, Ok(())), (9, Err(Stop::Limit))] {
        let input = format!("{}scan{}", "( ".repeat(depth), " )".repeat(depth));
        let mut visitor = Visitor::default();
        assert_eq!(visitor.parse(&input, 0, "command", 0), expected);
    }
}

#[test]
fn compound_budget_is_shared_with_substitutions() {
    for (body, expected) in [("scan", Ok(())), ("echo $(scan)", Err(Stop::Limit))] {
        let input = format!("{}{body}{}", "{ ".repeat(8), "; }".repeat(8));
        let mut visitor = Visitor::default();
        assert_eq!(visitor.parse(&input, 0, "command", 0), expected);
        assert_eq!(visitor.nesting, 0);
        assert_eq!(visitor.facts[0].4, "root");
    }
}

#[test]
fn command_boundary_keeps_the_first_finding() {
    for (prefix, verdict) in [("inspect", "deny"), ("build", "ask"), ("scan", "unknown")] {
        let source = format!("{prefix}{}", ";x".repeat(255));
        let mut exact = Visitor::default();
        exact.parse(&source, 0, "command", 0).unwrap();
        let mut over = Visitor::default();
        let result = over.parse(&format!("{source};inspect"), 0, "command", 0);
        assert_eq!(result, Err(Stop::Limit));
        assert_eq!(over.facts, exact.facts);
        assert_eq!(over.outcome(&result), verdict);
    }
}

#[test]
fn substitutions_and_arguments_share_the_command_budget() {
    let source = format!("{}echo $(scan)", "x;".repeat(252));
    let mut visitor = Visitor::default();
    visitor.parse(&source, 0, "command", 0).unwrap();
    assert_eq!(visitor.nodes, 256);
    let mut over = Visitor::default();
    assert_eq!(
        over.parse(&format!("x;{source}"), 0, "command", 0),
        Err(Stop::Limit)
    );
    assert!(!over.active("scan"));
}

#[test]
fn malformed_at_byte_limit() {
    let source = format!("echo '{}", "é".repeat(2045));
    assert_eq!(source.len(), 4096);
    let mut visitor = Visitor::default();
    assert_eq!(visitor.parse(&source, 0, "command", 0), Err(Stop::Syntax));
    assert_eq!(
        visitor.parse(&format!("{source}'"), 0, "command", 0),
        Err(Stop::Limit)
    );
}
