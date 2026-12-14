use super::*;

#[test]
fn each_error_is_one_line_naming_the_crate() {
    let error = r#"{"type":"diagnostic","fields":{"severity":"error","code":"rejected","message":"failed to satisfy license requirements","graphs":[{"Krate":{"name":"foldhash","version":"0.2.0"}}]}}"#;
    assert_eq!(
        finding(error).unwrap(),
        "[cargo-deny] rejected: failed to satisfy license requirements (foldhash 0.2.0)"
    );
    let warning = error.replace("\"error\"", "\"warning\"");
    assert!(finding(&warning).is_none());
    assert!(finding(r#"{"type":"summary","fields":{}}"#).is_none());
    assert!(finding("2026-12-14 fetching advisory database").is_none());
}

#[test]
fn only_rust_dependency_files_wake_it() {
    assert!(triggers("Cargo.lock") && triggers("crates/x/Cargo.toml") && triggers("deny.toml"));
    assert!(!triggers("src/main.rs") && !triggers("package-lock.json"));
}

#[test]
fn without_a_deny_toml_nothing_runs() {
    let dir = tempfile::tempdir().unwrap();
    let res = cargo_deny(dir.path(), &["Cargo.lock".to_string()]);
    assert!(res.ok() && res.notes.is_empty());
}
