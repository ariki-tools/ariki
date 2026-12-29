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
