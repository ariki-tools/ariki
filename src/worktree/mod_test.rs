use super::*;
use std::process::Command;

fn sh(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

/// A bare "origin" and a clone with one commit on main.
fn repo() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let origin = dir.path().join("origin.git");
    let clone = dir.path().join("app");
    sh(
        dir.path(),
        &["init", "-q", "--bare", "-b", "main", "origin.git"],
    );
    sh(
        dir.path(),
        &["clone", "-q", &origin.to_string_lossy(), "app"],
    );
    sh(
        &clone,
        &["commit", "-q", "--allow-empty", "-m", "chore: init"],
    );
    sh(&clone, &["push", "-q", "origin", "main"]);
    sh(&clone, &["remote", "set-head", "origin", "main"]);
    (dir, clone)
}

#[test]
fn parses_porcelain() {
    let text = "worktree /a\nHEAD 111\nbranch refs/heads/main\n\nworktree /b\nHEAD 222\ndetached\n";
    let trees = parse_list(text);
    assert_eq!(trees[0].branch, "main");
    assert_eq!(trees[1].branch, "");
    assert_eq!(trees[1].head, "222");
}

#[test]
fn new_sync_and_clean() {
    let (_dir, app) = repo();
    let cfg = Config::default();
    assert_eq!(base_branch(&app, &cfg), "main");
    let wt = create(&app, &cfg, "feat/x", None).unwrap();
    assert!(wt.ends_with("app.worktrees/feat-x"));
    // a fresh worktree is never cleaned, even though its tip is in main
    assert!(
        clean(&app, &cfg, true)
            .join("\n")
            .contains("nothing committed yet")
    );
    // main moves on origin: the branch falls behind, sync rebases it (never pushed)
    sh(
        &app,
        &["commit", "-q", "--allow-empty", "-m", "feat: upstream"],
    );
    sh(&app, &["push", "-q", "origin", "main"]);
    sh(&wt, &["commit", "-q", "--allow-empty", "-m", "feat: x"]);
    assert_eq!(behind(&wt, "origin/main"), 1);
    let report = sync(&wt, &cfg, false).join("\n");
    assert!(report.contains("rebased onto origin/main"), "{report}");
    assert_eq!(behind(&wt, "origin/main"), 0);
    // its work lands in main
    sh(&app, &["merge", "-q", "--ff-only", "feat/x"]);
    sh(&app, &["push", "-q", "origin", "main"]);
    // uncommitted work is never removed
    std::fs::write(wt.join("wip.txt"), "x").unwrap();
    assert!(
        clean(&app, &cfg, true)
            .join("\n")
            .contains("kept feat/x: uncommitted changes")
    );
    std::fs::remove_file(wt.join("wip.txt")).unwrap();
    assert!(
        clean(&app, &cfg, true)
            .join("\n")
            .contains("removed feat/x")
    );
    assert!(!wt.exists());
}

#[test]
fn unmerged_work_stays() {
    let (_dir, app) = repo();
    let cfg = Config::default();
    let wt = create(&app, &cfg, "feat/y", None).unwrap();
    sh(&wt, &["commit", "-q", "--allow-empty", "-m", "feat: y"]);
    let report = clean(&app, &cfg, true).join("\n");
    assert!(report.contains("kept feat/y: not merged"), "{report}");
    assert!(wt.exists());
}

#[test]
fn squash_merged_work_goes_extra_work_stays() {
    let (_dir, app) = repo();
    let cfg = Config::default();
    let wt = create(&app, &cfg, "feat/z", None).unwrap();
    std::fs::write(wt.join("z.txt"), "z").unwrap();
    sh(&wt, &["add", "z.txt"]);
    sh(&wt, &["commit", "-q", "-m", "feat: z1"]);
    std::fs::write(wt.join("z.txt"), "zz").unwrap();
    sh(&wt, &["commit", "-q", "-am", "feat: z2"]);
    // main gets the same change as one squashed commit
    sh(&app, &["merge", "-q", "--squash", "feat/z"]);
    sh(&app, &["commit", "-q", "-m", "feat: z (#1)"]);
    sh(&app, &["push", "-q", "origin", "main"]);
    sh(&app, &["fetch", "-q"]);
    assert!(
        clean(&app, &cfg, true)
            .join("\n")
            .contains("removed feat/z")
    );
    assert!(!wt.exists());
}

/// A worktree whose work is in main, in a repository that ignores `data/` and `node_modules/`.
fn landed_worktree() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let (dir, app) = repo();
    let wt = create(&app, &Config::default(), "feat/w", None).unwrap();
    std::fs::write(wt.join(".gitignore"), "data/\nnode_modules/\n").unwrap();
    sh(&wt, &["add", ".gitignore"]);
    sh(&wt, &["commit", "-q", "-m", "feat: w"]);
    sh(&app, &["merge", "-q", "--ff-only", "feat/w"]);
    sh(&app, &["push", "-q", "origin", "main"]);
    (dir, app, wt)
}

#[test]
fn ignored_data_stays_and_rebuilt_folders_go() {
    let (_dir, app, wt) = landed_worktree();
    let cfg = Config::default();
    for folder in ["data", "node_modules"] {
        std::fs::create_dir(wt.join(folder)).unwrap();
        std::fs::write(wt.join(folder).join("a"), "x").unwrap();
    }
    let report = clean(&app, &cfg, true).join("\n");
    assert!(
        report.contains("kept feat/w: ignored files found nowhere else: data/a"),
        "{report}"
    );
    assert!(wt.join("data/a").exists());
    let mut cfg = cfg;
    cfg.worktree.also_regenerable = vec!["data".into()];
    let report = clean(&app, &cfg, true).join("\n");
    assert!(report.contains("removed feat/w"), "{report}");
    assert!(!wt.exists());
}

#[test]
fn a_worktree_somebody_works_in_stays() {
    let (_dir, app, wt) = landed_worktree();
    let cfg = Config::default();
    let mut child = Command::new("sleep")
        .arg("60")
        .current_dir(&wt)
        .spawn()
        .unwrap();
    let report = clean(&app, &cfg, true).join("\n");
    let preview = clean(&app, &cfg, false).join("\n");
    child.kill().unwrap();
    child.wait().unwrap();
    let why = format!("kept feat/w: in use by sleep (pid {})", child.id());
    assert!(report.contains(&why), "{report}");
    assert!(preview.contains(&why), "{preview}");
    assert!(wt.exists());
    let report = clean(&app, &cfg, true).join("\n");
    assert!(report.contains("removed feat/w"), "{report}");
}

#[test]
fn a_file_written_after_the_first_look_is_seen_before_removing() {
    let (_dir, app, wt) = landed_worktree();
    let cfg = Config::default();
    let mut rules = rules::Rules::new(&app, &cfg);
    let tree = list(&app).into_iter().find(|t| t.branch == "feat/w");
    let tree = tree.unwrap();
    assert_eq!(keep::keep_reason(&app, &tree, &rules), None);
    std::fs::create_dir(wt.join("data")).unwrap();
    std::fs::write(wt.join("data/late"), "x").unwrap();
    let why = rules.at_risk_now(&wt).unwrap();
    assert!(why.contains("data/late"), "{why}");
}

#[test]
fn untracked_files_count_even_when_status_hides_them() {
    let (_dir, app, wt) = landed_worktree();
    sh(&app, &["config", "status.showUntrackedFiles", "no"]);
    std::fs::write(wt.join("notes.txt"), "x").unwrap();
    let report = clean(&app, &Config::default(), true).join("\n");
    assert!(report.contains("kept feat/w: uncommitted"), "{report}");
    assert!(wt.join("notes.txt").exists());
}

#[test]
fn an_untracked_file_written_late_stops_the_removal() {
    let (_dir, app, wt) = landed_worktree();
    let mut rules = rules::Rules::new(&app, &Config::default());
    let trees = list(&app);
    let tree = trees.iter().find(|t| t.branch == "feat/w").unwrap();
    sh(&app, &["config", "status.showUntrackedFiles", "no"]);
    std::fs::write(wt.join("late.txt"), "x").unwrap();
    let said = clean::remove_if_safe(&app, tree, &mut rules);
    assert_eq!(said, "· kept feat/w: uncommitted changes");
    assert!(wt.join("late.txt").exists());
}

#[test]
fn a_status_that_fails_is_not_clean() {
    let (dir, app, _) = landed_worktree();
    assert!(!dirty(&app));
    assert!(dirty(dir.path()));
}

#[test]
fn tidy_paths() {
    assert_eq!(
        tidy(Path::new("/a/shop/../shop.worktrees")),
        PathBuf::from("/a/shop.worktrees")
    );
}

fn log(dir: &Path) -> String {
    let out = Command::new("git")
        .args(["log", "--format=%s"])
        .current_dir(dir)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).to_string()
}

#[test]
fn stacked_branches_follow_their_parent_by_merge() {
    let (_dir, app) = repo();
    let mut cfg = Config::default();
    cfg.worktree.update = "merge".into();
    let f0 = create(&app, &cfg, "f0", None).unwrap();
    sh(&f0, &["commit", "-q", "--allow-empty", "-m", "feat: f0"]);
    let f1 = create(&app, &cfg, "f1", Some("f0")).unwrap();
    sh(&f1, &["commit", "-q", "--allow-empty", "-m", "feat: f1"]);
    assert_eq!(
        stack::parent(&app, "f1", "main", "origin/main", false),
        "f0"
    );
    assert_eq!(stack::depth(&app, "f1", "main", "origin/main"), 1);
    // main and f0 both move on
    sh(
        &app,
        &["commit", "-q", "--allow-empty", "-m", "feat: on main"],
    );
    sh(&app, &["push", "-q", "origin", "main"]);
    sh(
        &f0,
        &["commit", "-q", "--allow-empty", "-m", "feat: f0 more"],
    );
    let report = sync(&f1, &cfg, true).join("\n");
    assert!(report.contains("f0: merged origin/main"), "{report}");
    assert!(report.contains("f1: merged f0"), "{report}");
    let history = log(&f1);
    for subject in ["feat: f1", "feat: f0 more", "feat: on main"] {
        assert!(history.contains(subject), "{subject} missing:\n{history}");
    }
    // once f0 lands in main, f1 follows main
    sh(&app, &["merge", "-q", "--ff-only", "f0"]);
    sh(&app, &["push", "-q", "origin", "main"]);
    assert_eq!(
        stack::parent(&app, "f1", "main", "origin/main", false),
        "origin/main"
    );
}

#[test]
fn untracked_files_do_not_stop_a_sync() {
    let (_dir, app) = repo();
    let cfg = Config::default();
    std::fs::write(app.join(".DS_Store"), "finder").unwrap();
    let wt = create(&app, &cfg, "feat/w", None).unwrap();
    sh(&wt, &["commit", "-q", "--allow-empty", "-m", "feat: w"]);
    sh(&wt, &["push", "-q", "origin", "feat/w:main"]);
    let report = sync_base(&app, "main");
    assert!(report.contains("up to date"), "{report}");
    assert_eq!(behind(&app, "origin/main"), 0);
}

#[test]
fn clean_keeps_a_late_commit() {
    let (_dir, app, wt) = landed_worktree();
    let mut rules = rules::Rules::new(&app, &Config::default());
    let tree = list(&app)
        .into_iter()
        .find(|t| t.branch == "feat/w")
        .unwrap();
    sh(&wt, &["commit", "--allow-empty", "-qm", "fix: late"]);
    let late = git(&["rev-parse", "HEAD"], &wt);
    let said = clean::remove_if_safe(&app, &tree, &mut rules);
    assert!(said.contains("kept feat/w"), "{said}");
    assert!(wt.exists());
    assert_eq!(git(&["rev-parse", "refs/heads/feat/w"], &app), late);
}

#[test]
fn clean_preserves_missing_worktree_records() {
    let (dir, app, wt) = landed_worktree();
    std::fs::rename(&wt, dir.path().join("offline")).unwrap();
    for apply in [false, true] {
        let report = clean(&app, &Config::default(), apply);
        assert!(report.join("\n").contains("checkout directory unavailable"));
        assert!(list(&app).iter().any(|t| t.branch == "feat/w"));
    }
}

#[test]
fn conditional_delete_preserves_checked_out_and_advanced_refs() {
    let (_dir, app, wt) = landed_worktree();
    let tree = list(&app)
        .into_iter()
        .find(|t| t.branch == "feat/w")
        .unwrap();
    assert!(!clean::delete_if_unchanged(&app, &tree));
    sh(&wt, &["commit", "--allow-empty", "-qm", "fix: late"]);
    let late = git(&["rev-parse", "HEAD"], &wt);
    sh(&wt, &["switch", "--detach"]);
    assert!(!clean::branch::delete_ref(
        &app,
        "refs/heads/feat/w",
        &tree.head
    ));
    assert!(!clean::delete_if_unchanged(&app, &tree));
    assert_eq!(git(&["rev-parse", "refs/heads/feat/w"], &app), late);
    assert!(clean::delete_if_unchanged(
        &app,
        &Tree { head: late, ..tree }
    ));
    assert!(!local_branch_exists(&app, "feat/w"));
}

#[test]
fn a_recreated_branch_does_not_inherit_the_old_stack() {
    let (_dir, app, _) = landed_worktree();
    stack::set_parent(&app, "feat/w", "feat/other");
    sh(
        &app,
        &[
            "config",
            "--local",
            "branch.feat/w.merge",
            "refs/heads/feat/other",
        ],
    );
    clean(&app, &Config::default(), true);
    sh(&app, &["branch", "feat/w"]);
    for key in ["branch.feat/w.ariki-parent", "branch.feat/w.merge"] {
        assert!(git(&["config", "--local", key], &app).is_empty());
    }
}

#[test]
fn a_checkout_that_won_the_race_keeps_its_branch() {
    let (_dir, app, wt) = landed_worktree();
    let tree = list(&app)
        .into_iter()
        .find(|t| t.branch == "feat/w")
        .unwrap();
    let name = "refs/heads/feat/w";
    assert!(clean::branch::delete_ref(&app, name, &tree.head));
    assert!(!clean::after_delete::unused_after_delete(&app, &tree, name));
    assert_eq!(git(&["rev-parse", "HEAD"], &wt), tree.head);
    sh(&wt, &["commit", "--allow-empty", "-qm", "fix: newer"]);
    let newer = git(&["rev-parse", "HEAD"], &wt);
    assert_ne!(newer, tree.head);
    assert!(!clean::after_delete::unused_after_delete(&app, &tree, name));
    assert_eq!(git(&["rev-parse", "HEAD"], &wt), newer);
}

#[test]
fn cleanup_preserves_edits_hidden_by_index_flags() {
    for flag in ["--assume-unchanged", "--skip-worktree"] {
        let (_dir, app, wt) = landed_worktree();
        let cfg = Config::default();
        sh(&wt, &["update-index", flag, ".gitignore"]);
        std::fs::write(wt.join(".gitignore"), "local change").unwrap();
        assert!(!dirty(&wt));
        for apply in [false, true] {
            let report = clean(&app, &cfg, apply).join("\n");
            assert!(report.contains("index flags"), "{report}");
            assert_eq!(
                std::fs::read_to_string(wt.join(".gitignore")).unwrap(),
                "local change"
            );
        }
    }
}
