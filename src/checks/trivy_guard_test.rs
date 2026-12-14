use super::*;

#[test]
fn the_compromised_releases_are_refused() {
    let pin = |v: &str| Some(v.to_string());
    assert_eq!(refused(&[pin("0.69.4"), None]), Some("0.69.4"));
    let brew = pin("/opt/homebrew/Cellar/trivy/0.69.5/bin/trivy");
    assert_eq!(refused(&[None, brew]), Some("0.69.5"));
    assert_eq!(refused(&[pin("0.69.3"), pin("/usr/local/bin/trivy")]), None);
}
