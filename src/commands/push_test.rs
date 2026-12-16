use super::targets_head;

#[test]
fn scan_only_covers_head_and_deletions() {
    assert!(targets_head(
        "refs/heads/work 1234 refs/heads/work 1111",
        "1234"
    ));
    assert!(targets_head("(delete) 0000 refs/heads/work 1111", "1234"));
    assert!(!targets_head(
        "refs/heads/work 4567 refs/heads/work 1111",
        "1234"
    ));
    assert!(!targets_head("incomplete", "1234"));
}
