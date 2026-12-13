use super::*;

#[test]
fn functions_from_km_json() {
    let data = json!([{"path": "./a.rs", "functions": [{"name": "f", "complexity": 3}]}]);
    assert_eq!(
        functions_of(&data)[&("a.rs".to_string(), "f".to_string())],
        3
    );
    assert!(functions_of(&Value::Null).is_empty());
}

#[test]
fn score_cache_is_per_commit() {
    let dir = tempfile::tempdir().unwrap();
    let cache = dir.path().join("score.json");
    std::fs::write(&cache, r#"{"head": "abc", "score": 91.5, "grade": "A"}"#).unwrap();
    assert_eq!(cached_score(&cache, "abc"), Some((91.5, "A".to_string())));
    assert_eq!(cached_score(&cache, "def"), None);
}
