use super::*;

#[test]
fn the_typescript_rules_also_serve_tsx_and_javascript() {
    let all = rules();
    assert_eq!(all.split("\n---\n").count(), 14);
    for lang in [
        "rust",
        "python",
        "go",
        "typescript",
        "tsx",
        "javascript",
        "ruby",
    ] {
        assert_eq!(
            all.matches(&format!("language: {lang}\n")).count(),
            2,
            "{lang}"
        );
    }
}

#[test]
fn files_the_rules_cannot_read_are_left_out() {
    assert!(supported("src/a.tsx") && supported("lib/x.rb"));
    assert!(!supported("README.md") && !supported("Makefile"));
}
