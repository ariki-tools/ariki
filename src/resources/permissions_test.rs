use super::*;

#[test]
fn only_the_current_user_can_own_private_files_or_directories() {
    for bits in [0o600, 0o700] {
        assert!(user_only(51, bits, 51, bits));
        assert!(!user_only(0, bits, 51, bits));
        assert!(!user_only(52, bits, 51, bits));
        for extra in [0o001, 0o040, 0o002, 0o020, 0o4000] {
            assert!(!user_only(51, bits | extra, 51, bits));
        }
    }
}

#[test]
fn sticky_ancestors_must_be_system_owned() {
    assert!(trusted_parent(0, 0o1777, 51));
    assert!(trusted_parent(51, 0o755, 51));
    assert!(!trusted_parent(0, 0o777, 51));
    assert!(!trusted_parent(52, 0o755, 51));
    assert!(!trusted_parent(51, 0o1777, 51));
}
