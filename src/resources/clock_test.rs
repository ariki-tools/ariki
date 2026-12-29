use super::*;

#[test]
fn identity_requires_a_complete_nonzero_uuid() {
    let uuid = "01234567-89ab-cdef-0123-456789abcdef";
    assert_eq!(
        decode(uuid),
        Some(0x0123456789abcdef0123456789abcdef_u128.to_be_bytes())
    );
    assert_eq!(decode(uuid), decode(&uuid.to_uppercase()));
    for bad in [
        "",
        "00000000-0000-0000-0000-000000000000",
        &uuid[1..],
        &uuid.replace('-', ""),
        &uuid.replace('f', "z"),
        &format!("{uuid} "),
    ] {
        assert_eq!(decode(bad), None);
    }
}

#[test]
fn native_clock_is_shared_without_printing_identifiers() {
    let a = Clock::open()
        .expect("boot identity unavailable")
        .now()
        .unwrap();
    let b = Clock::open().unwrap().now().unwrap();
    assert!(a.boot == b.boot);
    assert!(a.millis > 0 && b.millis >= a.millis);
}
