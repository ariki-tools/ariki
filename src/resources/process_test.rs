use super::*;

#[test]
fn linux_reads_group_and_start_even_with_an_unusual_name() {
    let data = b"42 (a ) b\n\xff) S 9 42 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 987 99";
    assert_eq!(linux_identity(42, data), Some((42, 987)));
    assert_eq!(linux_identity(43, data), None);
    assert_eq!(linux_identity(42, b"42 (x) S 9 42"), None);
}

#[test]
fn only_confirmed_absence_proves_an_empty_group() {
    assert_eq!(group_error(Some(libc::ESRCH)), Group::Empty);
    for errno in [
        None,
        Some(libc::EPERM),
        Some(libc::EINTR),
        Some(libc::EINVAL),
    ] {
        assert_eq!(group_error(errno), Group::Unknown);
    }
    for id in [0, 1, u32::MAX] {
        assert!(Leader::inspect(id).is_none());
    }
}
