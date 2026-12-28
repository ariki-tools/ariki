use super::*;

fn settings() -> toml::Table {
    toml::from_str("max_concurrent = 2\nmin_idle_percent = 35\nmax_wait_seconds = 780").unwrap()
}

#[test]
fn accepts_exact_boundaries_and_converts_seconds_once() {
    let policy = Policy::read(settings()).unwrap();
    assert_eq!(policy.slots.get(), 2);
    assert_eq!(policy.min_idle_percent(), 35);
    assert_eq!(policy.wait_ms.get(), 780_000);
    for (idle, wait) in [(0, 1), (100, 4_294_967)] {
        let mut table = settings();
        table.insert("min_idle_percent".into(), idle.into());
        table.insert("max_wait_seconds".into(), wait.into());
        let policy = Policy::read(table).unwrap();
        assert_eq!(policy.min_idle_percent(), idle as u8);
        assert_eq!(policy.wait_ms.get(), wait as u32 * 1000);
    }
}

#[test]
fn reports_the_field_without_echoing_input() {
    for (key, high, message) in [
        ("max_concurrent", 4_294_967_296_i64, SLOTS),
        ("min_idle_percent", 101, IDLE),
        ("max_wait_seconds", 4_294_968, WAIT),
    ] {
        let mut table = settings();
        table.remove(key);
        assert_eq!(Policy::read(table.clone()), Err(message));
        for value in [
            (-1).into(),
            high.into(),
            "private-marker".into(),
            f64::NAN.into(),
            1.5.into(),
            true.into(),
        ] {
            table.insert(key.into(), value);
            assert_eq!(Policy::read(table.clone()), Err(message));
        }
        if key != "min_idle_percent" {
            table.insert(key.into(), 0.into());
            assert_eq!(Policy::read(table), Err(message));
        }
    }
    let mut table = settings();
    table.insert("private-marker".into(), "private-marker".into());
    assert_eq!(Policy::read(table), Err(UNKNOWN));
}

#[test]
fn misspelled_setting_reports_supported_keys_before_missing_values() {
    let mut table = settings();
    let value = table.remove("max_wait_seconds").unwrap();
    table.insert("max_wait_secs".into(), value);
    assert_eq!(Policy::read(table), Err(UNKNOWN));
}
