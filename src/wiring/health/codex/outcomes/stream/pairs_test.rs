use super::*;

fn sample() -> Start {
    let run = serde_json::json!({"run":{"scope":"thread","sourcePath":"/hooks.json","handlerType":"command","startedAt":1,"eventName":"stop","displayOrder":0}});
    start(&run).unwrap()
}

#[test]
fn repeated_stop_ids_count_against_the_total_capture_limit() {
    let mut pairs = Pairs::default();
    let key = "stop:0:/fixture/hooks.json";
    for _ in 0..256 {
        assert!(!pairs.begin(key, sample()).unwrap());
        assert!(pairs.begin(key, sample()).is_err());
        assert!(pairs.end(key, sample()).unwrap());
    }
    assert!(pairs.begin("extra", sample()).is_err());
    assert_eq!(pairs.finish().unwrap(), 256);
}
