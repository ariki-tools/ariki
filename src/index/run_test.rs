use super::*;
use crate::util::run;

const WITH_OUTPUT: Indexer = Indexer {
    tool: "fake-out",
    anchor: &["go.mod"],
    argv: &["sh", "-c", "printf index > \"$0\"", "{out}"],
    writes: None,
};

const IN_PLACE: Indexer = Indexer {
    tool: "fake-in-place",
    anchor: &["go.mod"],
    argv: &["sh", "-c", "printf index > index.scip"],
    writes: Some("index.scip"),
};

const FAILING: Indexer = Indexer {
    tool: "fake-failing",
    anchor: &["go.mod"],
    argv: &[
        "sh",
        "-c",
        "printf half > index.scip; echo cannot load packages >&2; exit 1",
    ],
    writes: Some("index.scip"),
};

const EDITING: Indexer = Indexer {
    tool: "fake-editing",
    anchor: &["go.mod"],
    argv: &[
        "sh",
        "-c",
        "printf x >> main.go; printf index > \"$0\"",
        "{out}",
    ],
    writes: None,
};

/// A repository with one commit, and its state.
fn repo() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    let git = |args: &[&str]| {
        let mut argv = vec!["git", "-c", "user.name=t", "-c", "user.email=t@t"];
        argv.extend(args);
        assert!(run(&argv, dir.path(), 30).ok(), "{args:?}");
    };
    git(&["init", "-q"]);
    std::fs::write(dir.path().join("main.go"), "package main\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "a"]);
    let at = state(dir.path()).unwrap();
    (dir, at)
}

#[test]
fn an_index_is_written_once_per_state() {
    let (dir, at) = repo();
    let root = dir.path();
    let first = one(root, &at, &WITH_OUTPUT, ".");
    assert_eq!(
        (first["ok"].clone(), first["note"].clone()),
        (json!(true), json!(""))
    );
    assert!(store::file(root, &at, "fake-out", ".").is_file());
    assert_eq!(one(root, &at, &WITH_OUTPUT, ".")["note"], "already indexed");
}

#[test]
fn an_index_written_in_place_is_moved_into_the_store() {
    let (dir, at) = repo();
    let root = dir.path();
    assert_eq!(one(root, &at, &IN_PLACE, ".")["ok"], true);
    assert!(
        !root.join("index.scip").exists(),
        "nothing is left in the project"
    );
    assert!(store::file(root, &at, "fake-in-place", ".").is_file());
}

#[test]
fn a_failed_run_says_why_and_leaves_nothing_behind() {
    let (dir, at) = repo();
    let root = dir.path();
    let failed = one(root, &at, &FAILING, ".");
    assert_eq!(
        (failed["ok"].clone(), failed["note"].clone()),
        (json!(false), json!("cannot load packages"))
    );
    assert!(
        !root.join("index.scip").exists(),
        "a half-written index is removed"
    );
    assert!(!store::file(root, &at, "fake-failing", ".").exists());
}

#[test]
fn an_index_scip_the_project_already_holds_is_left_alone() {
    let (dir, at) = repo();
    let root = dir.path();
    std::fs::write(root.join("index.scip"), "theirs").unwrap();
    let at = state(root).unwrap_or(at);
    assert_eq!(one(root, &at, &IN_PLACE, ".")["ok"], false);
    assert_eq!(
        std::fs::read_to_string(root.join("index.scip")).unwrap(),
        "theirs"
    );
}

#[test]
fn an_index_of_code_that_changed_meanwhile_is_not_kept() {
    let (dir, at) = repo();
    let root = dir.path();
    let edited = one(root, &at, &EDITING, ".");
    assert_eq!(edited["ok"], false);
    assert!(!store::file(root, &at, "fake-editing", ".").exists());
}
