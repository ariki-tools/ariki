use super::*;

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
    argv: &["sh", "-c", "echo cannot load packages >&2; exit 1"],
    writes: None,
};

#[test]
fn an_index_is_written_once_per_state() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let first = one(root, "s1", &WITH_OUTPUT, ".");
    assert!(
        !store::file(root, "s1", "fake-out", ".")
            .with_extension("scip.tmp")
            .exists()
    );
    assert_eq!(
        (first["ok"].clone(), first["note"].clone()),
        (json!(true), json!(""))
    );
    assert!(store::file(root, "s1", "fake-out", ".").is_file());
    assert_eq!(
        one(root, "s1", &WITH_OUTPUT, ".")["note"],
        "already indexed"
    );
}

#[test]
fn an_index_written_in_place_is_moved_into_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert_eq!(one(root, "s1", &IN_PLACE, ".")["ok"], true);
    assert!(
        !root.join("index.scip").exists(),
        "nothing is left in the project"
    );
    assert!(store::file(root, "s1", "fake-in-place", ".").is_file());
}

#[test]
fn a_failed_run_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let failed = one(dir.path(), "s1", &FAILING, ".");
    assert_eq!(failed["ok"], false);
    assert_eq!(failed["note"], "cannot load packages");
}

#[test]
fn an_index_scip_the_project_already_holds_is_left_alone() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("index.scip"), "theirs").unwrap();
    let refused = one(root, "s1", &IN_PLACE, ".");
    assert_eq!(refused["ok"], false);
    assert_eq!(
        std::fs::read_to_string(root.join("index.scip")).unwrap(),
        "theirs"
    );
}

#[test]
fn a_failed_run_leaves_no_index_behind() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let _ = one(root, "s1", &FAILING, ".");
    assert!(!store::file(root, "s1", "fake-failing", ".").exists());
    assert_eq!(
        one(root, "s1", &FAILING, ".")["ok"],
        false,
        "not taken for done"
    );
}
