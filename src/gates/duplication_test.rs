use super::overlap::first_overlap;
use super::*;

#[test]
fn hunk_boundaries_are_inclusive() {
    let location = Location {
        file_path: "src/a.rs".into(),
        start_line: 10,
        end_line: 17,
    };
    let overlap = |ranges: &[(usize, usize)]| first_overlap(&location, ranges);
    assert_eq!(overlap(&[]), None);
    assert_eq!(overlap(&[(1, 9), (18, 20)]), None);
    assert_eq!(overlap(&[(17, 18)]), Some((17, 17)));
    assert_eq!(overlap(&[(8, 10)]), Some((10, 10)));
    assert_eq!(overlap(&[(1, usize::MAX)]), Some((10, 17)));
    assert_eq!(overlap(&[(1, 2), (9, 12), (15, 19)]), Some((10, 12)));
}

#[test]
fn overlap_hint_escapes_paths_and_keeps_separate_hunks_separate() {
    let file = " a\nb.rs";
    let loc = Location {
        file_path: file.into(),
        start_line: 40,
        end_line: 52,
    };
    let message = overlap::check_file(file, &[loc], &[(38, 42), (49, 50)]).unwrap_err();
    assert_eq!(message.lines().count(), 1);
    assert!(message.contains(r#"" a\nb.rs":40-52. Review lines 40-42 first."#));
}

#[test]
fn missing_locations_or_truncated_reports_fail_closed() {
    let empty = r#"{"metrics":{"duplicated_lines":0,"total_code_lines":0,"duplicate_groups":0,"duplication_percentage":0},"groups":[]}"#;
    assert!(parse(empty).is_ok());
    assert!(parse(&empty.replace("groups\":0", "groups\":1")).is_err());
    assert!(parse(r#"{"metrics":{"duplicated_lines":6,"total_code_lines":100,"duplicate_groups":1,"duplication_percentage":6},"groups":[{"locations":[]}]}"#).is_err());
    assert!(parse("not json").is_err());
}

fn check_branch(diverged: bool) -> Result<(), String> {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let git = |args: &[&str]| {
        let output = crate::util::git_output(args, root, 10);
        assert!(output.ok(), "{args:?}");
    };
    git(&["init", "-q"]);
    git(&["config", "user.name", "test"]);
    git(&["config", "user.email", "test@example.org"]);
    std::fs::write(root.join("a.py"), "original\n").unwrap();
    git(&["add", "a.py"]);
    git(&["commit", "-qm", "base"]);
    git(&["branch", "topic"]);
    if diverged {
        git(&["rm", "-q", "a.py"]);
        git(&["commit", "-qm", "delete upstream"]);
    } else {
        git(&["config", "color.ui", "always"]);
    }
    git(&["branch", "upstream"]);
    git(&["checkout", "-q", "topic"]);
    if !diverged {
        std::fs::write(root.join("a.py"), "copied\n").unwrap();
    }
    git(&["commit", "-qam", "topic", "--allow-empty"]);
    let report = parse(
        r#"{"metrics":{"duplicated_lines":2,"total_code_lines":200,"duplicate_groups":1,"duplication_percentage":1},"groups":[{"locations":[{"file_path":"a.py","start_line":1,"end_line":1},{"file_path":"b.py","start_line":1,"end_line":1}]}]}"#,
    )?;
    changes::changed_blocks(&OfflineGit::new(root).unwrap(), "upstream", report)
}

#[test]
fn upstream_deletions_are_not_branch_additions() {
    check_branch(true).unwrap();
}

#[test]
fn forced_color_cannot_hide_added_lines() {
    assert!(
        check_branch(false)
            .unwrap_err()
            .contains("Added lines overlap")
    );
}

#[test]
fn rounded_percentages_do_not_set_the_policy() {
    let data = r#"{"metrics":{"duplicated_lines":1,"total_code_lines":3,"duplicate_groups":1,"duplication_percentage":33.33},"groups":[{"locations":[{"file_path":"a","start_line":1,"end_line":1},{"file_path":"b","start_line":1,"end_line":1}]}]}"#;
    assert!(parse(data).unwrap().metrics.ratio() > 33.33);
    assert!(parse(&data.replace("total_code_lines", "other")).is_err());
}

#[test]
fn a_verified_empty_git_tree_has_no_debt() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    assert!(crate::util::git_output(&["init", "-q"], root, 10).ok());
    let tree = crate::util::git_output(&["write-tree"], root, 10);
    assert!(tree.ok());
    let git = OfflineGit::new(root).unwrap();
    let empty = baseline::measure(&git, &tree.text).unwrap();
    assert_eq!(empty.metrics.ratio(), 0.0);
    assert!(baseline::committed(root, "missing").is_err());
}

#[test]
fn missing_subtrees_do_not_trigger_lazy_fetches() {
    use crate::util::git_output;
    let tmp = tempfile::tempdir().unwrap();
    let origin = tmp.path().join("origin");
    let clone = tmp.path().join("clone");
    std::fs::create_dir(&origin).unwrap();
    let git = |args: &[&str]| assert!(git_output(args, &origin, 10).ok(), "{args:?}");
    git(&["init", "-q"]);
    git(&["config", "user.name", "test"]);
    git(&["config", "user.email", "test@example.org"]);
    git(&["config", "uploadpack.allowFilter", "true"]);
    git(&["config", "uploadpack.allowAnySHA1InWant", "true"]);
    std::fs::create_dir(origin.join("src")).unwrap();
    std::fs::write(origin.join("src/app.py"), "VALUE = 1\n").unwrap();
    git(&["add", "."]);
    git(&["commit", "-qm", "base"]);
    git(&[
        "clone",
        "-q",
        "--no-local",
        "--no-checkout",
        "--filter=tree:1",
        ".",
        clone.to_str().unwrap(),
    ]);

    let packs = || {
        std::fs::read_dir(clone.join(".git/objects/pack"))
            .unwrap()
            .count()
    };
    let before = packs();
    let error = baseline::committed(&clone, "HEAD").unwrap_err();
    assert_eq!(packs(), before, "{error}");
    assert!(!error.contains("duplication"), "{error}");
    let expected = if git_output(&["--no-lazy-fetch", "version"], &clone, 10).ok() {
        "Cannot list committed files"
    } else {
        "needs Git 2.45"
    };
    assert!(error.contains(expected), "{error}");
}

#[test]
fn inverted_locations_are_rejected_before_intersection() {
    let report = serde_json::json!({
        "metrics": {"duplicated_lines": 6, "total_code_lines": 100, "duplicate_groups": 1},
        "groups": [{"locations": [
            {"file_path": "a.py", "start_line": 10, "end_line": 15},
            {"file_path": "b.py", "start_line": 1, "end_line": 6}
        ]}]
    });
    let mut broken = report.clone();
    broken["groups"][0]["locations"][0]["end_line"] = 5.into();
    assert!(parse(&report.to_string()).is_ok());
    assert!(parse(&broken.to_string()).is_err());
}
