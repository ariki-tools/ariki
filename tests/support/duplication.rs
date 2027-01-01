//! Use real Kimün on ordinary Git history, without an independent project budget.
use super::{Repo, has_km};

const BLOCK: &str = "def weight(items):\n    total = 0\n    for row in items:\n        size = row.width * row.height\n        density = row.mass / size\n        level = row.level + 2\n        total += density * level\n    return total\n";

fn git(repo: &Repo, args: &[&str]) {
    let out = repo.git(args);
    assert!(out.status.success(), "{out:?}");
}

fn commit(repo: &Repo) {
    git(repo, &["add", "."]);
    git(repo, &["commit", "-qm", "test: compare trees"]);
}

fn setup() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    git(&repo, &["init", "-q", "-b", "target"]);
    repo.write("original.py", BLOCK);
    repo
}

fn check(repo: &Repo, base: &str, expected: bool, needle: &str) -> String {
    let out = repo.run(&["ariki", "ci", "--base", base], None);
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.success(), expected, "{log}");
    assert!(log.contains(needle), "{log}");
    log
}

// A Git without `--no-lazy-fetch`, as shipped before 2.45.
fn old_git(repo: &Repo) -> String {
    use std::os::unix::fs::PermissionsExt;
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|git| git.is_file())
        .unwrap();
    let bin = repo.data.path().join("old-git");
    std::fs::create_dir(&bin).unwrap();
    let shim = bin.join("git");
    let script = format!(
        "#!/bin/sh\n[ \"$1\" = --no-lazy-fetch ] && exit 129\nexec '{}' \"$@\"\n",
        real.display()
    );
    std::fs::write(&shim, script).unwrap();
    std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o755)).unwrap();
    format!("PATH={}:{}", bin.display(), std::env::var("PATH").unwrap())
}

#[test]
fn older_git_checks_a_full_clone_and_explains_a_partial_one() {
    if !has_km() {
        return;
    }
    let repo = setup();
    repo.write(
        ".ariki.toml",
        "[gate]\nprogressive_duplication = true\nprogressive_complexity = true\nprogressive_maintainability_min = 65\n",
    );
    commit(&repo);
    git(&repo, &["switch", "-qc", "feature"]);
    repo.write("note.py", "VALUE = 1\n");
    commit(&repo);
    let path = old_git(&repo);
    let ci = || {
        let ariki = env!("CARGO_BIN_EXE_ariki");
        let out = repo.run(&["env", &path, ariki, "ci", "--base", "target"], None);
        let log = String::from_utf8_lossy(&out.stdout).into_owned();
        (out.status.success(), log)
    };
    let (ok, log) = ci();
    assert!(ok, "{log}");
    git(&repo, &["config", "remote.origin.promisor", "false"]);
    let (ok, log) = ci();
    assert!(ok, "{log}");
    git(&repo, &["config", "remote.origin.promisor", "true"]);
    let (ok, log) = ci();
    assert!(!ok && log.contains("needs Git 2.45"), "{log}");
}

#[test]
fn strict_default_rejects_new_debt_and_clean_projects_stay_protected() {
    if !has_km() {
        return;
    }
    let repo = setup();
    commit(&repo);
    git(&repo, &["switch", "-qc", "feature"]);
    repo.write("copy.py", BLOCK);
    commit(&repo);
    check(&repo, "target", false, "[km dups]");
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    commit(&repo);
    check(&repo, "target", false, "target 5%");
}

#[test]
fn stacked_branch_reports_the_fork_and_rejects_a_diluted_copy() {
    if !has_km() {
        return;
    }
    let repo = setup();
    repo.write("existing.py", BLOCK);
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    commit(&repo);
    let fork = repo.git(&["rev-parse", "HEAD"]);
    let sha = String::from_utf8(fork.stdout).unwrap();
    git(&repo, &["branch", "stacked"]);
    std::fs::remove_file(repo.path("existing.py")).unwrap();
    commit(&repo);
    git(&repo, &["switch", "-q", "stacked"]);
    repo.write("guide.md", "Document this branch.\n");
    commit(&repo);
    let log = check(&repo, "target", true, sha.trim());
    assert!(!log.contains("reused cached"));
    let second = check(&repo, "target", true, "target 5%");
    assert!(!second.contains("reused cached"));
    git(&repo, &["mv", "existing.py", "moved.py"]);
    commit(&repo);
    check(&repo, "target", false, "Added lines overlap");
    git(&repo, &["mv", "moved.py", "existing.py"]);
    commit(&repo);
    git(&repo, &["branch", "parent"]);
    repo.write("new.py", BLOCK);
    let generated = (0..1000)
        .map(|i| format!("row_{i} = {i}\n"))
        .collect::<String>();
    repo.write("generated.py", &generated);
    commit(&repo);
    check(&repo, "parent", false, "Added lines overlap");
    std::fs::remove_file(repo.path("new.py")).unwrap();
    std::fs::remove_file(repo.path("existing.py")).unwrap();
    commit(&repo);
    check(&repo, "parent", true, "head 0.0000%");
}

#[test]
fn snapshot_honors_tracked_ignore_rules_without_hiding_visible_copies() {
    if !has_km() {
        return;
    }
    let repo = setup();
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    repo.write("generated.py", BLOCK);
    repo.write(".gitignore", "/generated.py\n");
    git(&repo, &["add", "-f", "generated.py"]);
    commit(&repo);
    git(&repo, &["switch", "-qc", "topic"]);
    repo.write("guide.md", "Only documentation changed.\n");
    commit(&repo);
    let log = check(&repo, "target", true, "head 0.0000%");
    assert!(log.contains(" 0.0000% (0/8 lines) -> head"), "{log}");
    repo.write("visible.py", BLOCK);
    commit(&repo);
    check(&repo, "target", false, "head 50.0000% (8/16 lines)");
}

#[test]
fn reports_the_added_line_inside_a_larger_match() {
    if !has_km() {
        return;
    }
    let repo = setup();
    let different = BLOCK.replace("row.width", "row.depth");
    repo.write("peer.py", &different);
    repo.write("existing.py", BLOCK);
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    commit(&repo);
    git(&repo, &["switch", "-qc", "topic"]);
    // Move the match while keeping the project ratio and duplicate count stable.
    repo.write("existing.py", &different);
    repo.write("peer.py", BLOCK);
    commit(&repo);
    let log = check(&repo, "target", false, "Added lines overlap");
    assert!(log.contains("Review line 4 first."), "{log}");
    assert!(log.contains("km dups --show-all --format json"), "{log}");
    assert!(!log.contains("row.width"), "{log}");
    let push = repo.run(&["ariki", "push-check", "--base", "target"], None);
    assert!(!push.status.success() && format!("{push:?}").contains("Review line 4 first."));

    let json = repo.run(
        &[
            "ariki",
            "ci",
            "--base",
            "target",
            "--json",
            "--health-details",
        ],
        None,
    );
    assert!(!json.status.success());
    let report: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(report["status"], "failed");
    assert!(!report.to_string().contains("peer.py"));
}
