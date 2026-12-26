use super::*;

fn sample() -> Start {
    let run = serde_json::json!({"run":{"scope":"thread","sourcePath":"/hooks.json","handlerType":"command","startedAt":1,"eventName":"stop","displayOrder":0}});
    start(&run).unwrap()
}

#[test]
fn completed_ids_cannot_be_reused_or_evicted() {
    let mut pairs = Pairs::default();
    for id in 0..256 {
        let key = id.to_string();
        assert!(!pairs.begin(&key, sample()).unwrap());
        assert!(pairs.end(&key, sample()).unwrap());
        assert!(pairs.begin(&key, sample()).is_err());
    }
    assert!(pairs.begin("extra", sample()).is_err());
    assert_eq!(pairs.finish().unwrap(), 256);
}
