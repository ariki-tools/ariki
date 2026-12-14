use super::*;

#[test]
fn a_tool_that_cannot_start_is_not_a_finding() {
    let shim =
        "mise ERROR No version is set for shim: actionlint. Run `mise use -g actionlint@1.7.12`";
    assert!(unavailable(1, shim));
    assert!(unavailable(127, "actionlint: not found"));
    assert!(!unavailable(
        1,
        "ci.yml:3:5: unexpected key \"on\" [syntax-check]"
    ));
}
