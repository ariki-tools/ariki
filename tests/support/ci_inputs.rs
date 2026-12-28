//! What a verdict depends on beyond the tree: installed scanners and tool warnings.
use super::{Repo, scanner_repo};
use serde_json::Value;

#[cfg(unix)]
#[test]
fn a_cached_pass_does_not_survive_a_removed_scanner() {
    let (repo, bin) = scanner_repo();
    use std::os::unix::fs::PermissionsExt;
    let scanner = bin.join("semgrep");
    std::fs::remove_file(&scanner).unwrap();
    std::fs::write(&scanner, "#!/bin/sh\nexit 0\n").unwrap();
    let permissions =
        |mode| std::fs::set_permissions(&scanner, std::fs::Permissions::from_mode(mode)).unwrap();
    permissions(0o755);
    let path = format!("PATH={}", bin.display());
    let ariki = env!("CARGO_BIN_EXE_ariki");
    let run = || {
        let out = repo.run(
            &["env", &path, ariki, "ci", "--json", "--base", "HEAD^"],
            None,
        );
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    assert_eq!(run()["status"], "passed");
    assert_eq!(run()["steps"][0]["cached"], true);
    permissions(0o644);
    let disabled = run();
    assert_eq!(disabled["steps"][0]["cached"], false, "{disabled}");
    assert_ne!(disabled["status"], "passed");
    permissions(0o755);
    assert_eq!(run()["status"], "passed");
    std::fs::remove_file(&scanner).unwrap();
    let after = run();
    assert_eq!(after["status"], "incomplete", "{after}");
    assert_eq!(after["steps"][0]["cached"], false);
}

// Kimün warns on stderr in a shallow clone. The report on stdout must still parse.
#[cfg(unix)]
#[test]
fn a_kimun_warning_does_not_break_the_documentation_check() {
    use std::os::unix::fs::PermissionsExt;
    let repo = Repo::new();
    repo.write(".ariki.toml", "[gate]\nstale_docs=true\n");
    let bin = repo.data.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let km = bin.join("km");
    let script = r#"#!/bin/sh
[ "$1" = impact ] && echo '{"documentation":{"stale":[]}}'
echo 'warning: shallow clone' >&2
"#;
    std::fs::write(&km, script).unwrap();
    std::fs::set_permissions(&km, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!("PATH={}:{}", bin.display(), std::env::var("PATH").unwrap());
    let out = repo.run(&["env", &path, env!("CARGO_BIN_EXE_ariki"), "check"], None);
    assert!(out.status.success(), "{out:?}");
}
