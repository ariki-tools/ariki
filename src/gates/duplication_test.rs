use super::changes::overlaps;
use super::*;

#[test]
fn hunk_boundaries_are_inclusive() {
    let location = Location {
        file_path: "src/a.rs".into(),
        start_line: 10,
        end_line: 17,
    };
    assert!(!overlaps(&location, &[(1, 9), (18, 20)]));
    assert!(overlaps(&location, &[(17, 18)]));
    assert!(overlaps(&location, &[(8, 10)]));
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
    changes::changed_blocks(root, "upstream", report)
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
    let empty = baseline::measure(root, &tree.text).unwrap();
    assert_eq!(empty.metrics.ratio(), 0.0);
    assert!(baseline::measure(root, "missing").is_err());
}
