use ariki::{config::Config, guard::Decision};

pub fn measure(check: fn(&str, &Config) -> (Decision, &'static str)) {
    let id: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let cases: serde_json::Value =
        serde_json::from_str(include_str!("../../../../docs/rfcs/0011-shell-cases.json")).unwrap();
    let case = &cases[id - 1];
    assert_eq!(case["id"], id);
    let input = case["input"].as_str().unwrap();
    let mut cfg = Config::default();
    cfg.guard.extra_deny = vec!["^inspect$".into()];
    let (decision, coverage) = check(input, &cfg);
    println!("{} {coverage}", decision.as_str());
}
