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
