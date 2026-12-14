//! A scratch repository for the graph tests: files committed, then the working changes.

use crate::util::run;
use std::path::Path;

fn git(root: &Path, args: &[&str]) {
    let mut argv = vec!["git", "-c", "user.name=t", "-c", "user.email=t@t"];
    argv.extend(args);
    assert!(run(&argv, root, 30).ok(), "git {args:?}");
}

fn put(root: &Path, files: &[(&str, &str)]) {
    for (name, text) in files {
        let path = root.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

/// `before` committed, then `after` written over it.
pub(crate) fn changed(before: &[(&str, &str)], after: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    put(dir.path(), before);
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "base"]);
    put(dir.path(), after);
    dir
}

pub(crate) fn names(files: &[(&str, &str)]) -> Vec<String> {
    files.iter().map(|f| f.0.to_string()).collect()
}
