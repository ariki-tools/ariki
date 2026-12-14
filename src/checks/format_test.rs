use super::*;
use std::process::Command;

const MESSY: &str = "fn main(){let x=1;}\n";
const TIDY: &str = "fn main() {\n    let x = 1;\n}\n";

fn git(root: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(root)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn repo(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git(dir.path(), &["init", "-q"]);
    for (name, text) in files {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    git(dir.path(), &["add", "-A"]);
    git(dir.path(), &["commit", "-qm", "init", "--allow-empty"]);
    dir
}

fn edit(root: &Path, name: &str, text: &str) -> Vec<String> {
    std::fs::write(root.join(name), text).unwrap();
    format_files(root, &[name.to_string()])
}

fn read(root: &Path, name: &str) -> String {
    std::fs::read_to_string(root.join(name)).unwrap()
}

#[test]
fn new_and_tidy_files_are_formatted_after_an_edit() {
    let dir = repo(&[("tidy.rs", TIDY)]);
    let root = dir.path();
    assert_eq!(edit(root, "new.rs", MESSY), ["new.rs"]);
    assert_eq!(read(root, "new.rs"), TIDY);
    assert_eq!(edit(root, "tidy.rs", MESSY), ["tidy.rs"]);
    assert_eq!(read(root, "tidy.rs"), TIDY);
    assert!(edit(root, "tidy.rs", TIDY).is_empty(), "nothing to do");
}

#[test]
fn a_file_that_was_never_formatted_is_left_alone() {
    let dir = repo(&[("legacy.rs", MESSY)]);
    let messier = "fn main(){let x=2;}\n";
    assert!(edit(dir.path(), "legacy.rs", messier).is_empty());
    assert_eq!(read(dir.path(), "legacy.rs"), messier);
}

#[test]
fn code_that_does_not_parse_is_left_alone() {
    let dir = repo(&[]);
    let broken = "fn main( {\n";
    assert!(edit(dir.path(), "broken.rs", broken).is_empty());
    assert_eq!(read(dir.path(), "broken.rs"), broken);
}
