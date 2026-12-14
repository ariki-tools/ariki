use super::*;

#[test]
fn a_run_by_hand_trusts_the_indexers_it_ran() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join(".ariki-state")).unwrap();
    assert!(trusted(root).is_empty());
    trust(root, &["scip-go"]);
    trust(root, &["scip-dart", "scip-go"]);
    assert_eq!(trusted(root), ["scip-dart", "scip-go"]);
}
