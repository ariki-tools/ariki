use super::*;

#[test]
fn a_report_keeps_only_what_lands_on_added_lines() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git = |args: &[&str]| {
        let ok = std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .status()
            .unwrap()
            .success();
        assert!(ok);
    };
    git(&["init", "-q"]);
    std::fs::create_dir(root.join("src")).unwrap();
    std::fs::write(root.join("src/a.txt"), "old teh\n").unwrap();
    git(&["add", "-A"]);
    git(&["commit", "-qm", "i"]);
    std::fs::write(root.join("src/a.txt"), "old teh\nnew teh\n").unwrap();
    let report =
        "[typos] a.txt:1:5: error: `teh`\n[typos] a.txt:2:5: error: `teh`\n[typos] summary";
    let kept = on_added(root, &root.join("src"), report).unwrap();
    assert_eq!(kept, "[typos] a.txt:2:5: error: `teh`\n[typos] summary");
    assert!(on_added(root, &root.join("src"), "[typos] a.txt:1:5: old").is_none());
}
