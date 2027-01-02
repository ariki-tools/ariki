use super::macos::parse;
use super::*;

fn at(cwd: &Path) -> Vec<Process> {
    vec![Process {
        pid: 7,
        name: "zsh".into(),
        cwd: cwd.into(),
    }]
}

#[test]
fn reads_the_fields_of_lsof() {
    let text = "p12\nczsh\nfcwd\nn/a b/c\np13\ncnode\nfcwd\nn/d\n";
    let found = parse(text);
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].pid, found[0].name.as_str()), (12, "zsh"));
    assert_eq!(found[0].cwd, Path::new("/a b/c"));
    assert_eq!((found[1].pid, found[1].name.as_str()), (13, "node"));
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
