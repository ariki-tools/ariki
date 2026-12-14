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

#[test]
fn a_tool_that_lists_what_it_would_change_fails_on_the_list() {
    if !crate::util::which("gofmt") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.go"), "package a\nfunc  F( ) {}\n").unwrap();
    std::fs::write(root.join("b.go"), "package a\n\nfunc F() {}\n").unwrap();
    let gofmt = ("gofmt", &["gofmt", "-l"][..]);
    assert_eq!(
        run_tool(root, root, gofmt, &["a.go"]).problems,
        ["[gofmt] a.go"]
    );
    assert!(run_tool(root, root, gofmt, &["b.go"]).ok());
}
