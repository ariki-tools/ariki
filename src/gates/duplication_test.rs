use super::changes::overlaps;
use super::*;

#[test]
fn hunk_boundaries_are_inclusive() {
    let location = Location {
        file_path: "src/a.rs".into(),
        start_line: 10,
        end_line: 17,
    };
    assert!(!overlaps(&location, &[(1, 9), (18, 20)]));
    assert!(overlaps(&location, &[(17, 18)]));
    assert!(overlaps(&location, &[(8, 10)]));
}

#[test]
fn missing_locations_or_truncated_reports_fail_closed() {
    let empty = r#"{"metrics":{"duplicate_groups":0,"duplication_percentage":0},"groups":[]}"#;
    assert!(parse(empty).is_ok());
    assert!(parse(&empty.replace(":0,", ":1,")).is_err());
    assert!(parse(r#"{"metrics":{"duplicate_groups":1,"duplication_percentage":6},"groups":[{"locations":[]}]}"#).is_err());
    assert!(parse("not json").is_err());
}
