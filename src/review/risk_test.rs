use super::*;

#[test]
fn routes_by_thresholds() {
    let cfg = crate::config::Config::default().review;
    assert_eq!(tier_for(10, &cfg), Tier::None);
    assert_eq!(tier_for(25, &cfg), Tier::Fast);
    assert_eq!(tier_for(60, &cfg), Tier::Panel);
}

#[test]
fn sensitive_paths() {
    let markers = crate::config::Config::default().review.sensitive_paths;
    assert!(is_sensitive("src/Auth/session.rs", &markers));
    assert!(is_sensitive(".github/workflows/ci.yml", &markers));
    assert!(!is_sensitive("src/parser.rs", &markers));
}

#[test]
fn a_changed_lockfile_adds_ten_points_and_names_it() {
    let files = ["src/a.rs", "web/package-lock.json", "Cargo.lock"].map(String::from);
    let (points, why) = flagged(&files, 10, "dependencies changed", is_lockfile);
    assert_eq!(
        (points, why.as_str()),
        (
            10,
            "dependencies changed: web/package-lock.json, Cargo.lock"
        )
    );
    let none = ["src/a.rs".to_string()];
    assert_eq!(flagged(&none, 10, "dependencies changed", is_lockfile).0, 0);
}
