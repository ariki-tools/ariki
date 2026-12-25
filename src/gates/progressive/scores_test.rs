use super::*;

fn trend(old: f64, new: f64) -> Trend {
    let point = |score| Score {
        grade: Some(if score >= 90.0 { "A" } else { "C" }.into()),
        score: Some(score),
        files: 1,
    };
    Trend {
        git_ref: "fork".into(),
        before: point(old),
        after: point(new),
    }
}

#[test]
fn below_target_only_existing_debt_can_hold_or_improve() {
    let check = |a, b| trend(a, b).judge("fork", "head", "B");
    assert!(check(70., 70.).unwrap().contains("inherited"));
    assert!(check(70., 71.).is_ok());
    assert!(check(70., 69.9999999).is_err());
    assert!(check(90., 70.).is_err());
    assert!(check(70., 90.).is_ok());
}

#[test]
fn no_self_baseline_or_unverifiable_score() {
    let mut t = trend(70., 70.);
    assert!(t.judge("fork", "fork", "B").is_err());
    assert!(t.judge("wrong", "head", "B").is_err());
    assert!(t.judge("fork", "head", "Z").is_err());
    t.before.files = 0;
    assert!(t.judge("fork", "head", "B").is_err());
    assert!(serde_json::from_str::<Trend>("{}").is_err());
}

#[test]
fn first_code_must_reach_the_target() {
    let empty =
        || serde_json::from_str::<Score>(r#"{"files":0,"score":null,"grade":null}"#).unwrap();
    let mut t = trend(70., 70.);
    t.before = empty();
    assert!(t.judge("fork", "head", "B").is_err());
    t.after = trend(90., 90.).after;
    assert!(t.judge("fork", "head", "B").is_ok());
    t.after = empty();
    assert!(
        t.judge("fork", "head", "B")
            .unwrap()
            .contains("nothing to grade")
    );
    assert!(serde_json::from_str::<Score>(r#"{"files":0}"#).is_err());
}

#[test]
fn disappearing_measurements_cannot_erase_a_grade() {
    let mut t = trend(70., 70.);
    t.after = serde_json::from_str(r#"{"files":0,"grade":null,"score":null}"#).unwrap();
    assert!(
        t.judge("fork", "head", "B")
            .unwrap_err()
            .contains("disappeared")
    );
}
