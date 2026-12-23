use super::*;

#[test]
fn only_regular_files_inside_the_snapshot_are_written() {
    assert_eq!(
        entry("100644 blob abc\t a.rs").unwrap(),
        Some(("abc", Path::new(" a.rs")))
    );
    assert_eq!(entry("120000 blob abc\tlink").unwrap(), None);
    assert_eq!(entry("160000 commit abc\tmodule").unwrap(), None);
    assert!(entry("100644 blob abc\t../outside").is_err());
    assert!(entry("100644 blob abc\t/absolute").is_err());
    assert!(entry("100644 blob abc\t.git/config").is_err());
    assert!(entry("100644 blob abc\tnested/.GiT/config").is_err());
}

#[test]
fn truncated_or_mismatched_blobs_do_not_count_as_a_baseline() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("nested/name");
    assert!(blob(&mut &b"other blob 1\na\n"[..], "abc", &path).is_err());
    assert!(blob(&mut &b"abc blob 40\na\n"[..], "abc", &path).is_err());
    let complete = tmp.path().join("binary");
    blob(&mut &b"abc blob 3\na\0b\n"[..], "abc", &complete).unwrap();
    assert_eq!(std::fs::read(complete).unwrap(), b"a\0b");
}
