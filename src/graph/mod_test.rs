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

fn removed(name: &str, at: &str) -> Effect {
    Effect {
        name: name.into(),
        kind: Kind::Removed,
        at: at.into(),
        callers: vec![],
        common: false,
    }
}

#[test]
fn kimun_answers_only_for_the_same_function_in_the_same_file_or_the_files_it_read() {
    let by_name = vec![
        removed("parse", "cmd/main.go:3"),
        removed("parse", "a.py:1"),
        removed("tidy", "b.py:4"),
    ];
    let told = kimun::Told {
        effects: vec![removed("parse", "a.py")],
        covered: vec!["b.py".into()],
    };
    let merged = merge(by_name, told);
    let names: Vec<(&str, &str)> = merged
        .iter()
        .map(|e| (e.name.as_str(), e.at.as_str()))
        .collect();
    assert_eq!(names, [("parse", "cmd/main.go:3"), ("parse", "a.py")]);
}
