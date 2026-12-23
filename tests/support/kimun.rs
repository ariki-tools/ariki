//! A missing local tool may skip fixtures. A broken installation must fail.
use std::process::Command;

pub(super) fn has_km() -> bool {
    let probe = Command::new("km").arg("--version").output();
    km_available(probe.map(|o| o.status), std::env::var_os("CI").is_some())
}

fn km_available(probe: std::io::Result<std::process::ExitStatus>, ci: bool) -> bool {
    match probe {
        Err(e) if !ci && e.kind() == std::io::ErrorKind::NotFound => false,
        Err(e) => panic!("Cannot start km --version: {e}"),
        Ok(status) => {
            assert!(status.success(), "km --version failed: {status}");
            true
        }
    }
}

#[test]
fn only_local_runs_can_skip_missing_kimun() {
    let missing = || Err(std::io::ErrorKind::NotFound.into());
    assert!(!km_available(missing(), false));
    assert!(std::panic::catch_unwind(|| km_available(missing(), true)).is_err());
}

#[test]
#[should_panic(expected = "km --version failed")]
fn a_broken_kimun_is_never_optional() {
    use std::os::unix::process::ExitStatusExt;
    km_available(Ok(std::process::ExitStatus::from_raw(1 << 8)), false);
}
