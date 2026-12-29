use super::*;
use std::fs;

#[test]
fn only_inactive_promisors_allow_the_older_git_fallback() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(git_output(&["init", "-q"], root, 10).ok());
    let detect = |config| {
        fs::write(root.join(".git/config"), config).unwrap();
        partial_clone(root)
    };
    assert!(!detect("[remote \"a\"]\npromisor = off\n").unwrap());
    assert!(detect("[remote \"a\"]\npromisor\n[remote \"b\"]\npromisor = no\n").unwrap());
    assert!(detect("[remote \"a\"]\npartialCloneFilter = blob:none\n").unwrap());
    assert!(detect("[remote \"a\"]\npromisor = maybe\n").is_err());
}
