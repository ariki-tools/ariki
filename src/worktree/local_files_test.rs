use super::*;
use crate::util::run_data;
use std::fs;
use std::path::PathBuf;

/// A repository that ignores some files, standing for a worktree, and a main checkout beside it.
fn checkouts() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (main, tree) = (dir.path().join("main"), dir.path().join("tree"));
    fs::create_dir(&main).unwrap();
    assert!(run_data(&["git", "init", "-q", "tree"], dir.path(), None, 30).ok());
    put(&tree, ".gitignore", ".env\n*.db\ndata/\nnode_modules/\n");
    (dir, main, tree)
}

fn put(root: &Path, path: &str, text: &str) {
    let file = root.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|n| n.to_string()).collect()
}

#[test]
fn what_a_tool_rebuilds_may_go() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "node_modules/a/index.js", "x");
    put(&tree, "web/node_modules/b/cache.db", "x");
    put(&tree, "data/node_modules/c.js", "x");
    assert_eq!(reason(&main, &tree, &names(&["node_modules"])), None);
    assert!(reason(&main, &tree, &[]).is_some());
}

#[test]
fn a_name_must_match_a_whole_part_of_the_path() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "data/build-notes.txt", "x");
    assert!(reason(&main, &tree, &names(&["build"])).is_some());
}

#[test]
fn a_path_counts_from_the_root_and_an_empty_name_matches_nothing() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "data/tmp/a", "x");
    assert_eq!(reason(&main, &tree, &names(&["data/tmp"])), None);
    for other in ["tmp/a", "data/tm", "web/data/tmp", "", "/"] {
        assert!(reason(&main, &tree, &names(&[other])).is_some(), "{other}");
    }
}

#[test]
fn local_data_stays_and_is_named() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "data/año 1.txt", "x");
    let why = reason(&main, &tree, &[]).unwrap();
    assert_eq!(why, "ignored files found nowhere else: data/año 1.txt");
    for n in 0..4 {
        put(&tree, &format!("{n}.db"), "x");
    }
    let why = reason(&main, &tree, &[]).unwrap();
    assert!(why.ends_with("and 2 more"), "{why}");
}

#[test]
fn a_copy_of_the_main_checkout_may_go_until_it_differs() {
    let (_dir, main, tree) = checkouts();
    put(&main, ".env", "KEY=1");
    put(&tree, ".env", "KEY=1");
    assert_eq!(reason(&main, &tree, &[]), None);
    put(&tree, ".env", "KEY=2");
    assert!(reason(&main, &tree, &[]).unwrap().contains(".env"));
}

#[test]
fn a_link_to_the_only_file_cannot_save_it_from_removal() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "local.db", "only here");
    std::os::unix::fs::symlink(tree.join("local.db"), main.join("local.db")).unwrap();
    assert!(reason(&main, &tree, &[]).unwrap().contains("local.db"));
}

#[test]
fn a_linked_directory_cannot_stand_in_for_a_copy() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "data/nested/notes", "only here");
    std::os::unix::fs::symlink(tree.join("data"), main.join("data")).unwrap();
    assert!(
        reason(&main, &tree, &[])
            .unwrap()
            .contains("data/nested/notes")
    );
}

#[test]
fn a_link_in_the_worktree_is_not_a_regular_copy() {
    let (_dir, main, tree) = checkouts();
    put(&main, "local.db", "same target");
    std::os::unix::fs::symlink(main.join("local.db"), tree.join("local.db")).unwrap();
    assert!(reason(&main, &tree, &[]).unwrap().contains("local.db"));
}

#[test]
fn special_files_are_not_empty_copies() {
    // Socket addresses on macOS can be shorter than the runner's temporary path.
    let dir = tempfile::tempdir_in("/tmp").unwrap();
    let main = dir.path().join("main");
    let tree = dir.path().join("tree");
    fs::create_dir(&main).unwrap();
    put(&tree, "local.db", "");
    let _socket = std::os::unix::net::UnixListener::bind(main.join("local.db")).unwrap();
    assert!(!copied(&main, &tree, "local.db"));
    assert!(!copied(&tree, &main, "local.db"));
}

#[test]
fn compare_empty_files_and_the_last_partial_block() {
    let (_dir, main, tree) = checkouts();
    let path = "data/nested/cache";
    let text = "x".repeat(65_537);
    for root in [&main, &tree] {
        put(root, "empty.db", "");
        put(root, path, &text);
    }
    assert_eq!(reason(&main, &tree, &[]), None);
    put(&tree, path, &format!("{}y", &text[..65_536]));
    assert!(reason(&main, &tree, &[]).unwrap().contains(path));
}

#[test]
fn a_checkout_inside_the_tree_would_disappear_too() {
    let (_dir, _main, tree) = checkouts();
    let nested = tree.join("data");
    put(&tree, "local.db", "same");
    put(&nested, "local.db", "same");
    assert!(!copied(&nested, &tree, "local.db"));
}

#[test]
fn untracked_files_git_does_not_ignore_are_not_its_business() {
    let (_dir, main, tree) = checkouts();
    put(&tree, "notes.txt", "x");
    assert_eq!(reason(&main, &tree, &[]), None);
}

#[test]
fn an_unreadable_ignored_directory_keeps_the_worktree() {
    use std::fs::{Permissions, set_permissions};
    use std::os::unix::fs::PermissionsExt;

    let (_dir, main, tree) = checkouts();
    put(&tree, "data/only.db", "unique");
    let data = tree.join("data");
    let saved = fs::metadata(&data).unwrap().permissions();
    set_permissions(&data, Permissions::from_mode(0o000)).unwrap();
    let unreadable = fs::read_dir(&data).is_err();
    let result = reason(&main, &tree, &[]);
    set_permissions(&data, saved).unwrap();

    // Privileged processes may still be able to enumerate the directory.
    let expected = if unreadable {
        "could not list"
    } else {
        "data/only.db"
    };
    assert!(result.unwrap().contains(expected));
}

#[test]
fn a_listing_git_cannot_give_never_means_empty() {
    let dir = tempfile::tempdir().unwrap();
    let why = reason(dir.path(), &dir.path().join("gone"), &[]).unwrap();
    assert!(why.contains("could not list"), "{why}");
}

#[test]
fn a_name_that_is_not_utf8_never_means_empty() {
    assert_eq!(ignored::paths(b"a\0b/\0".to_vec()).unwrap(), ["a", "b/"]);
    assert_eq!(ignored::paths(b"caf\xe9.db\0.env\0".to_vec()), None);
}

/// macOS refuses such a name.
#[cfg(target_os = "linux")]
#[test]
fn a_file_with_such_a_name_keeps_the_worktree() {
    use std::os::unix::ffi::OsStrExt;
    let (_dir, main, tree) = checkouts();
    put(&tree, ".env", "x");
    fs::write(tree.join(std::ffi::OsStr::from_bytes(b"caf\xe9.db")), "x").unwrap();
    assert!(
        reason(&main, &tree, &[])
            .unwrap()
            .contains("could not list")
    );
}

#[test]
fn two_entries_that_cannot_be_read_are_not_copies() {
    let (_dir, main, tree) = checkouts();
    for (root, target) in [(&main, "one"), (&tree, "two")] {
        fs::create_dir(root.join(target)).unwrap();
        std::os::unix::fs::symlink(target, root.join(".env")).unwrap();
    }
    assert!(reason(&main, &tree, &[]).unwrap().contains(".env"));
}
