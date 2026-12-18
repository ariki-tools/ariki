use super::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn upgrades_only_selected_formulae_then_checks_their_binaries() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path();
    let log = bin.join("log");
    let script = format!("#!/bin/sh\necho \"$@\" >> '{}'\n", log.display());
    for name in ["brew", "km"] {
        fs::write(bin.join(name), &script).unwrap();
        fs::set_permissions(bin.join(name), fs::Permissions::from_mode(0o755)).unwrap();
    }
    assert!(run_in(bin, &[]).is_err());
    run_in(bin, &[Tool::Kimun, Tool::Kimun]).unwrap();
    let calls = fs::read_to_string(&log).unwrap();
    assert_eq!(
        calls
            .matches("upgrade --formula lnds/kimun/kimun\n")
            .count(),
        1
    );
    assert!(calls.ends_with("--version\n"));
    assert!(!calls.contains("ariki-tools"));
    fs::write(bin.join("brew"), "#!/bin/sh\nexit 1\n").unwrap();
    assert!(run_in(bin, &[Tool::Kimun]).is_err());
}
