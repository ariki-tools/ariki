use super::*;

fn at(cwd: &Path) -> Vec<Process> {
    vec![Process {
        pid: 7,
        name: "zsh".into(),
        cwd: cwd.into(),
    }]
}

#[test]
fn a_process_in_a_subfolder_uses_it_and_one_in_a_sibling_does_not() {
    let dir = tempfile::tempdir().unwrap();
    let real = dir.path().canonicalize().unwrap();
    let wt = real.join("feat");
    std::fs::create_dir(&wt).unwrap();
    let why = reason(&wt, Some(&at(&wt.join("web"))));
    assert_eq!(why.as_deref(), Some("in use by zsh (pid 7)"));
    assert_eq!(reason(&wt, Some(&at(&real.join("feat-2")))), None);
}

#[test]
fn an_unknown_listing_never_means_free() {
    let why = reason(Path::new("/nowhere"), None).unwrap();
    assert!(why.contains("could not check"), "{why}");
}

#[test]
fn this_process_is_in_the_listing() {
    let here = std::env::current_dir().unwrap().canonicalize().unwrap();
    let all = processes().expect("a trusted listing");
    let me = all.iter().find(|p| p.pid == std::process::id()).unwrap();
    assert_eq!(me.cwd, here);
}

#[test]
fn a_folder_with_accents_and_line_breaks_is_read_whole() {
    let dir = tempfile::tempdir().unwrap();
    let wt = dir.path().join("peñailillo\nx");
    std::fs::create_dir(&wt).unwrap();
    let mut child = std::process::Command::new("sleep")
        .arg("60")
        .current_dir(&wt)
        .spawn()
        .unwrap();
    let why = reason(&wt, processes().as_deref());
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(why, Some(format!("in use by sleep (pid {})", child.id())));
}
