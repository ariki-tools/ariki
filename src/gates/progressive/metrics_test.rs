use super::super::maintainability::Maintainability;
use super::*;

#[test]
fn namesakes_cannot_hide_a_new_violation_in_a_lower_average() {
    assert!(!allowed(&[24, 10], &[16, 16], 15));
    assert!(allowed(&[24, 10], &[24, 10], 15));
    assert!(allowed(&[24], &[20], 15));
    assert!(!allowed(&[24], &[25], 15));
    assert!(!allowed(&[], &[16], 15));
    assert!(allowed(&[], &[15], 15));
}

#[test]
fn missing_measurements_are_not_zero() {
    assert!(serde_json::from_str::<Function>(r#"{"name":"sample"}"#).is_err());
    assert!(serde_json::from_str::<Maintainability>(r#"{"path":"a.py"}"#).is_err());
}
