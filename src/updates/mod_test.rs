use super::*;
use std::time::SystemTime;

fn enabled(dir: &Path, mode: Mode) {
    save(
        dir,
        &Policy {
            mode,
            tools: vec![Tool::Kimun],
        },
    )
    .unwrap();
}

#[test]
fn off_and_invalid_settings_never_upgrade() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    update(dir, |_| panic!()).unwrap();
    enabled(dir, Mode::Off);
    update(dir, |_| panic!()).unwrap();
    fs::write(dir.join(POLICY), "mode='session'\ntools=['unlisted']").unwrap();
    assert!(update(dir, |_| panic!()).is_err());
}

#[test]
fn daily_serializes_sessions_and_retries_after_a_day() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    enabled(dir, Mode::Daily);
    update(dir, |tools| {
        assert_eq!(tools, [Tool::Kimun]);
        update(dir, |_| panic!("concurrent upgrade"))
    })
    .unwrap();
    update(dir, |_| panic!("already ran")).unwrap();
    let result = dir.join(RESULT);
    File::open(&result)
        .unwrap()
        .set_modified(SystemTime::now() - Duration::from_secs(86401))
        .unwrap();
    assert!(update(dir, |_| Err(io::Error::other("offline"))).is_err());
    assert!(fs::read_to_string(result).unwrap().contains("offline"));
    update(dir, |_| panic!("retry storm")).unwrap();
}

#[test]
fn session_runs_again_and_respects_opt_out() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    enabled(dir, Mode::Session);
    let mut calls = 0;
    for _ in 0..20 {
        update(dir, |_| {
            calls += 1;
            Ok(())
        })
        .unwrap();
    }
    assert_eq!(calls, 20);
    enabled(dir, Mode::Off);
    update(dir, |_| panic!()).unwrap();
}

#[test]
fn daily_policy_accepts_just_a_mode_and_handles_clock_skew() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join(POLICY), "mode='daily'").unwrap();
    assert_eq!(read(dir).unwrap().tools, [Tool::Ariki, Tool::Kimun]);
    File::create(dir.join(RESULT))
        .unwrap()
        .set_modified(SystemTime::now() + Duration::from_secs(3600))
        .unwrap();
    update(dir, |_| panic!("clock moved backwards")).unwrap();
}
