use super::*;
use std::process::Command;

fn setting(root: &Path, value: &str) {
    assert!(
        Command::new("git")
            .args(["config", "filter.lfs.process", value])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
}

#[test]
fn approval_checks_the_id_before_prompting_and_again_before_writing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    setting(root, "git-lfs filter-process");
    let id = commands::fingerprint(root).unwrap().unwrap();
    assert!(approve(root, "", || panic!("unexpected prompt")).is_err());
    let result = approve(root, &id[..16], || {
        setting(root, "changed");
        Ok(())
    });
    assert!(result.unwrap_err().to_string().contains("changed"));
}
