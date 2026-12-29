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
