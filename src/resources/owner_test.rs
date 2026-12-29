use super::*;

#[test]
fn reuse_and_missing_identity_are_inconclusive() {
    assert_eq!(classify(11, Some((7, 11))), Presence::Live);
    assert_eq!(classify(11, Some((7, 12))), Presence::Unknown);
    assert_eq!(classify(11, None), Presence::Unknown);
    for code in [None, Some(libc::EPERM), Some(libc::EINTR)] {
        assert_eq!(lookup_error(code), Presence::Unknown);
    }
    assert_eq!(lookup_error(Some(libc::ESRCH)), Presence::Gone);
}
