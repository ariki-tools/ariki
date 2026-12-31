//! What a merge brings in unchanged was not written here, so no gate charges for it.
use super::{Repo, SIMPLE, TANGLED, has_km, stderr};

const BLOCK: &str = "def weight(items):\n    total = 0\n    for row in items:\n        size = row.width * row.height\n        density = row.mass / size\n        level = row.level + 2\n        total += density * level\n    return total\n";

fn git(repo: &Repo, args: &[&str]) {
    let out = repo.git(args);
    assert!(out.status.success(), "{args:?} {out:?}");
}

// Fixture history stands in for commits made and checked elsewhere.
fn commit(repo: &Repo) {
    git(repo, &["add", "."]);
    git(
        repo,
        &["commit", "-q", "--no-verify", "-m", "test: fixture"],
    );
}

/// Both sides change `app.py`; the other branch also adds code below today's bar.
fn conflicted() -> Repo {
    let repo = Repo::new();
    git(&repo, &["switch", "-qc", "upstream"]);
    repo.write("app.py", "def total(items):\n    return 1\n");
    repo.write("tangled.py", TANGLED);
    repo.write("guide.md", "Read [the helper](tangled.py).\n");
    commit(&repo);
    git(&repo, &["switch", "-q", "work"]);
    repo.write("app.py", "def total(items):\n    return 2\n");
    commit(&repo);
    assert!(!repo.git(&["merge", "upstream"]).status.success());
    repo
}

#[test]
fn a_conflict_merge_is_not_charged_for_incoming_files() {
    if !has_km() {
        return;
    }
    let repo = conflicted();
    repo.write("app.py", SIMPLE);
    git(&repo, &["add", "app.py"]);
    let merged = repo.git(&["commit", "-qm", "chore: merge upstream"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
}

#[test]
fn a_conflict_merge_still_checks_what_the_resolution_writes() {
    if !has_km() {
        return;
    }
    for file in ["app.py", "tangled.py"] {
        let repo = conflicted();
        repo.write("app.py", SIMPLE);
        repo.write(file, &TANGLED.replace("total", "resolved"));
        git(&repo, &["add", "."]);
        let merged = repo.git(&["commit", "-qm", "chore: merge upstream"]);
        assert!(!merged.status.success(), "{file}");
        assert!(stderr(&merged).contains(file), "{}", stderr(&merged));
    }
}

#[test]
fn a_conflict_merge_asks_for_docs_only_for_its_own_changes() {
    if !has_km() {
        return;
    }
    let repo = conflicted();
    repo.write(".ariki.toml", "[gate]\nstale_docs=true\n");
    repo.write("app.py", SIMPLE);
    git(&repo, &["add", "."]);
    let merged = repo.git(&["commit", "-qm", "chore: merge upstream"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
}

/// A pushed branch, then `target` moves on with duplication of its own.
fn diverged() -> (Repo, tempfile::TempDir) {
    let repo = Repo::new();
    let remote = tempfile::tempdir().unwrap();
    let url = remote.path().to_str().unwrap();
    git(&repo, &["init", "-q", "--bare", url]);
    git(&repo, &["remote", "add", "origin", url]);
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    // Kimün's own budget is a separate limit that these tiny trees would exceed.
    std::fs::remove_file(repo.path(".kimun.toml")).unwrap();
    commit(&repo);
    git(
        &repo,
        &["push", "-q", "--no-verify", "origin", "work:main", "work"],
    );
    git(&repo, &["switch", "-qc", "upstream"]);
    repo.write("one.py", BLOCK);
    repo.write("two.py", BLOCK);
    commit(&repo);
    git(&repo, &["switch", "-q", "work"]);
    repo.write("mine.py", "VALUE = 1\n");
    commit(&repo);
    (repo, remote)
}

#[test]
fn a_push_is_not_charged_for_what_the_default_branch_brought() {
    if !has_km() {
        return;
    }
    let (repo, _remote) = diverged();
    git(
        &repo,
        &["push", "-q", "--no-verify", "origin", "upstream:main"],
    );
    git(&repo, &["fetch", "-q", "origin"]);
    git(&repo, &["merge", "-q", "--no-edit", "origin/main"]);
    let pushed = repo.git(&["push", "origin", "work"]);
    assert!(pushed.status.success(), "{}", stderr(&pushed));
}

#[test]
fn merging_an_unpublished_branch_does_not_hide_it_from_the_push() {
    if !has_km() {
        return;
    }
    let (repo, _remote) = diverged();
    git(&repo, &["merge", "-q", "--no-edit", "upstream"]);
    let pushed = repo.git(&["push", "origin", "work"]);
    assert!(!pushed.status.success());
    assert!(stderr(&pushed).contains("[km dups]"), "{}", stderr(&pushed));
}
