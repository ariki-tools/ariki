use super::*;

const LIB: &str = "def parse(x):\n    return x\n";
const APP: &str = "from a import parse\n\ndef main():\n    parse(1)\n";

#[test]
fn callers_are_found_across_the_repository() {
    if !available() {
        return;
    }
    let dir = fixture::changed(&[("a.py", LIB)], &[("b.py", APP)]);
    let found = callers(dir.path(), "parse");
    let expected = Caller {
        file: "b.py".into(),
        line: 4,
        within: Some("main".into()),
        calls: vec![],
    };
    assert_eq!(found, [expected]);
    assert!(callers(dir.path(), "missing").is_empty());
}

#[test]
fn changed_since_counts_commits_edits_and_new_files() {
    let dir = fixture::changed(&[("a.py", LIB)], &[("b.py", APP)]);
    let root = dir.path();
    std::fs::write(root.join("a.py"), "x = 1\n").unwrap();
    assert_eq!(changed_since(root, "HEAD"), ["a.py", "b.py"]);
}
