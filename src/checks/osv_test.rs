use super::*;
use crate::util::run;

const BASE: &str = "version = 3\n\n[[package]]\nname = \"itoa\"\nversion = \"1.0.11\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";
const ADDED: &str = "\n[[package]]\nname = \"smallvec\"\nversion = \"1.6.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n";

fn git(root: &Path, args: &[&str]) {
    let mut argv = vec!["git", "-c", "user.name=t", "-c", "user.email=t@t"];
    argv.extend(args);
    assert!(run(&argv, root, 30).ok(), "git {args:?}");
}

#[test]
fn only_the_vulnerabilities_a_push_adds_fail_it() {
    let runs = run(&["osv-scanner", "--version"], Path::new("."), 30).ok();
    if !runs {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    std::fs::write(root.join("osv-scanner.toml"), "").unwrap();
    std::fs::write(root.join("Cargo.lock"), BASE).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "base"]);
    let lock = vec!["Cargo.lock".to_string()];
    let clean = osv(root, "HEAD", &lock);
    if !clean.notes.is_empty() {
        return; // osv.dev out of reach: nothing to judge offline
    }
    assert!(clean.ok());
    std::fs::write(root.join("Cargo.lock"), format!("{BASE}{ADDED}")).unwrap();
    git(root, &["commit", "-qam", "smallvec"]);
    let found = osv(root, "HEAD~1", &lock);
    if !found.notes.is_empty() {
        return; // osv.dev out of reach: nothing to judge offline
    }
    assert!(
        found.problems[0].contains("smallvec 1.6.0 RUSTSEC-2021-0003"),
        "{found:?}"
    );
    assert!(osv(root, "HEAD", &lock).ok(), "already there at the base");
}
