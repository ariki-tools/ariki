use super::*;

#[test]
fn an_index_is_named_by_its_tool_and_project_root() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = file(root, "abc", "scip-go", "svc/api");
    assert!(path.ends_with("index/abc/scip-go-svc_api.scip"), "{path:?}");
    assert!(file(root, "abc", "scip-go", ".").ends_with("abc/scip-go-_.scip"));
}

#[test]
fn the_last_run_is_kept_for_its_status() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(base(root)).unwrap();
    record(root, "abc", &[json!({"tool": "scip-go", "ok": true})]);
    let last = status(root);
    assert_eq!(last["state"], "abc");
    assert_eq!(last["results"][0]["tool"], "scip-go");
}
