use super::*;

#[test]
fn hunks() {
    assert_eq!(hunk("@@ -3,2 +3,4 @@ fn a()"), Some((3, 6)));
    assert_eq!(hunk("@@ -10 +12 @@"), Some((12, 12)));
    assert_eq!(
        hunk("@@ -5,3 +4,0 @@"),
        None,
        "a pure deletion adds nothing"
    );
}

#[test]
fn only_added_lines_count() {
    let diff = "diff --git a/x b/x\n@@ -1,0 +2,2 @@\n+a\n+b\n@@ -9 +11 @@\n-c\n+d\n";
    let added = Some(parse(diff));
    assert_eq!(added, Some(vec![(2, 3), (11, 11)]));
    assert!(covers(&added, 3) && covers(&added, 11));
    assert!(!covers(&added, 1) && !covers(&added, 10));
    assert!(covers(&None, 999), "a new file is all added");
}
