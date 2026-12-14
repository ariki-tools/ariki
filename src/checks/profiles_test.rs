use super::*;

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn tools(groups: &BTreeMap<(usize, PathBuf), BTreeSet<String>>) -> Vec<&str> {
    groups.keys().map(|(i, _)| PROFILES[*i].tool).collect()
}

#[test]
fn a_tool_runs_only_when_the_project_chose_it() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "api/go.mod", "module x");
    write(root, "api/internal/a/a.go", "package a");
    write(root, "db/migrations/1.sql", "select 1;");
    let files = [
        "api/internal/a/a.go".to_string(),
        "db/migrations/1.sql".to_string(),
    ];
    assert!(
        groups(root, &files, &BTreeSet::new()).is_empty(),
        "no config, no pin"
    );
    write(root, "api/.golangci.yml", "version: \"2\"");
    write(root, ".squawk.toml", "pg_version = \"18\"");
    let found = groups(root, &files, &BTreeSet::new());
    assert_eq!(tools(&found), ["golangci-lint", "squawk"]);
    let skip = BTreeSet::from(["squawk"]);
    assert_eq!(tools(&groups(root, &files, &skip)), ["golangci-lint"]);
}

#[test]
fn each_tool_runs_from_its_anchor_with_relative_arguments() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "api/go.mod", "module x");
    write(root, "api/.golangci.yml", "");
    write(root, "api/internal/a/a.go", "package a");
    write(root, "api/internal/a/b.go", "package a");
    write(root, "api/main.go", "package main");
    let files = ["api/internal/a/a.go", "api/internal/a/b.go", "api/main.go"].map(String::from);
    let found = groups(root, &files, &BTreeSet::new());
    let ((_, cwd), args) = found.iter().next().unwrap();
    assert_eq!(cwd, &root.join("api"));
    assert_eq!(args.iter().collect::<Vec<_>>(), [".", "./internal/a"]);
}

#[test]
fn only_migrations_and_workflows_reach_squawk_and_zizmor() {
    let squawk = &PROFILES[1];
    assert!((squawk.applies)("db/migrations/0001_init.sql"));
    assert!(!(squawk.applies)("queries/users.sql"));
    let zizmor = &PROFILES[2];
    assert!((zizmor.applies)(".github/workflows/ci.yml"));
    assert!(!(zizmor.applies)("deploy/app.yml"));
}

#[test]
fn buf_lints_each_proto_file_from_its_module_with_a_path_flag() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "api/buf.yaml", "version: v2\n");
    write(root, "api/acme/v1/a.proto", "syntax = \"proto3\";\n");
    write(root, "api/acme/v1/b.txt", "");
    let files = ["api/acme/v1/a.proto", "api/acme/v1/b.txt"].map(String::from);
    let found = groups(root, &files, &BTreeSet::new());
    assert_eq!(tools(&found), ["buf"]);
    let ((_, cwd), args) = found.iter().next().unwrap();
    assert_eq!(cwd, &root.join("api"));
    assert_eq!(args.iter().collect::<Vec<_>>(), ["--path=acme/v1/a.proto"]);
}
