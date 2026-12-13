use super::*;

fn key(name: &str) -> (String, String) {
    ("a.rs".to_string(), name.to_string())
}

#[test]
fn new_function_above_limit_fails_old_one_unchanged_passes() {
    let m = Measure {
        new_scores: HashMap::new(),
        old_scores: HashMap::new(),
        new_fns: HashMap::from([(key("tangled"), 20), (key("legacy"), 30)]),
        old_fns: HashMap::from([(key("legacy"), 30)]),
    };
    let mut res = Findings::default();
    judge_functions(&mut res, &m, 15);
    assert_eq!(res.problems.len(), 1);
    assert!(res.problems[0].contains("tangled"));
}

#[test]
fn files_fail_only_when_worse_and_below_the_project() {
    assert!(matches!(
        judge_file("a", 70.0, Some(80.0), 90.0, 0.5),
        Some(Err(_))
    ));
    assert!(matches!(
        judge_file("a", 95.0, Some(99.0), 90.0, 0.5),
        Some(Ok(_))
    ));
    assert!(judge_file("a", 80.0, Some(80.0), 90.0, 0.5).is_none());
    assert!(matches!(
        judge_file("a", 60.0, None, 90.0, 0.5),
        Some(Err(_))
    ));
    assert!(judge_file("a", 95.0, None, 90.0, 0.5).is_none());
}
