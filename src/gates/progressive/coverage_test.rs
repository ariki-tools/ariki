use super::*;

#[test]
fn incomplete_or_unexpected_records_are_errors() {
    for text in [
        "D\0partial",
        "D\0",
        "D\0\0",
        "R100\0old\0",
        "R100\0old\0\0",
        "M\0file\0",
        "R049\0a\0b\0",
        "R101\0a\0b\0",
        "Rbad\0a\0b\0",
    ] {
        assert!(parse(text).is_err(), "{text:?}");
    }
}

#[test]
fn only_deletions_release_the_measurement_obligation() {
    let changes = parse("D\0removed\0R050\0old\0 new\nname \0").unwrap();
    let old = BTreeMap::from([
        ("removed".into(), ()),
        ("old".into(), ()),
        ("kept".into(), ()),
    ]);
    let current = BTreeMap::from([(" new\nname ".into(), ()), ("kept".into(), ())]);
    changes.require("metric", &old, &current).unwrap();
    let error = changes
        .require("metric", &old, &BTreeMap::new())
        .unwrap_err();
    assert!(error.contains("2 missing in total"));
    assert!(parse("").unwrap().require("metric", &old, &old).is_ok());
}
