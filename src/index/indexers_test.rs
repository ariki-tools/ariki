use super::*;
use crate::util::run;

fn repo(files: &[&str]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    assert!(run(&["git", "init", "-q"], dir.path(), 30).ok());
    for f in files {
        let path = dir.path().join(f);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
    dir
}

#[test]
fn an_indexer_runs_where_its_manifests_are_outside_vendored_code() {
    let dir = repo(&[
        "go.mod",
        "svc/api/go.mod",
        "vendor/x/go.mod",
        "app/pubspec.yaml",
    ]);
    let go = &INDEXERS[0];
    assert_eq!(go.roots(dir.path()), [".", "svc/api"]);
    assert_eq!(INDEXERS[1].roots(dir.path()), ["app"]);
}

#[test]
fn the_project_chooses_its_indexers() {
    let dir = repo(&["go.mod"]);
    let mut cfg = Config::default();
    assert!(chosen(dir.path(), &cfg).is_empty());
    cfg.index.tools = vec!["scip-go".into()];
    let tools: Vec<&str> = chosen(dir.path(), &cfg).iter().map(|i| i.tool).collect();
    assert_eq!(tools, ["scip-go"]);
}

#[test]
fn the_command_names_the_output_and_the_project() {
    let dir = repo(&[]);
    let python = &INDEXERS[3];
    let argv = python.command(dir.path(), "svc/billing", Path::new("/tmp/out.scip"));
    assert_eq!(
        argv,
        [
            "scip-python",
            "index",
            ".",
            "--project-name",
            "billing",
            "--output",
            "/tmp/out.scip"
        ]
    );
}
