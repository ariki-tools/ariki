use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;
use std::process::Command;

#[path = "support/git_path.rs"]
mod git_path;

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .envs([
            ("GIT_AUTHOR_NAME", "t"),
            ("GIT_COMMITTER_NAME", "t"),
            ("GIT_AUTHOR_EMAIL", "t@example.org"),
            ("GIT_COMMITTER_EMAIL", "t@example.org"),
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}

fn check(dir: &Path, args: &[&str], ok: bool, message: &str) {
    let out = Command::new(env!("CARGO_BIN_EXE_ariki"))
        .args(args)
        .current_dir(dir)
        .envs([
            (
                // Real Git diagnostics, independent of the host sandbox.
                "GIT_TRACE",
                "1".to_string(),
            ),
            (
                "PATH",
                format!("{}:/usr/bin:/bin", dir.parent().unwrap().display()),
            ),
        ])
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.success(), ok, "{text}");
    assert!(text.contains(message), "{text}");
    assert!(!text.contains("synthetic-output"));
}

#[test]
fn guides_first_change_without_installing_hooks() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let guide = |s| check(dir, &["guide"], true, s);
    guide("git init");
    git(dir, &["init", "-q", "-b", "work"]);
    guide("first change");
    std::fs::write(dir.join("file.txt"), "first").unwrap();
    guide("ariki check to review");
    git(dir, &["add", "."]);
    guide("check --stage");
    std::fs::write(dir.join("file.txt"), "second").unwrap();
    guide("git diff --cached");
    git(dir, &["commit", "-qam", "test: first"]);
    guide("ariki ci");
    assert!(!dir.join(".ariki.toml").exists());
    assert!(!dir.join(".git/hooks/pre-commit").exists());
}

fn scanner(path: &Path, body: &str) {
    std::fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn required_scanner_uses_tracked_rules_and_runs_again_after_success() {
    let temp = tempfile::tempdir().unwrap();
    let dir = &temp.path().join("repo");
    let ci = |ok, s| check(dir, &["ci", "--base", "HEAD"], ok, s);
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    std::fs::write(
        dir.join(".ariki.toml"),
        "[checks]\nrequired_sast='semgrep'\n",
    )
    .unwrap();
    std::fs::write(dir.join(".opengrep.yml"), "rules: []").unwrap();
    symlink(".opengrep.yml", dir.join(".semgrep.yml")).unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "test: rules"]);
    check(dir, &["guide"], true, "requires semgrep");
    ci(false, "regular file");
    std::fs::remove_file(dir.join(".semgrep.yml")).unwrap();
    std::fs::write(dir.join(".semgrep.yml"), "rules: []").unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "test: local rules"]);
    scanner(&temp.path().join("opengrep"), "exit 0");
    ci(false, "Cannot start semgrep");
    let tool = temp.path().join("semgrep");
    scanner(
        &tool,
        r#"case "$*" in
      "scan --error --quiet --emacs --metrics=off --strict --config .semgrep.yml -- .") exit 0 ;;
      *) exit 2 ;;
    esac"#,
    );
    scanner(&temp.path().join("km"), "exit 0");
    scanner(&temp.path().join("gitleaks"), "exit 0");
    check(dir, &["ci", "--strict", "--base", "HEAD"], true, "✓ health");
    ci(true, "ariki ci");
    check(
        dir,
        &["push-check", "--base", "HEAD"],
        true,
        "semgrep project scan passed",
    );
    scanner(&tool, "echo synthetic-output; exit 1");
    ci(false, "reported problems");
    check(
        dir,
        &["push-check", "--base", "HEAD"],
        false,
        "reported problems",
    );
    scanner(&tool, "exit 2");
    ci(false, "exit 2");
    scanner(&tool, "echo changed > changed.txt");
    ci(false, "clean checkout");
}

#[test]
fn required_opengrep_uses_its_own_rules() {
    let temp = tempfile::tempdir().unwrap();
    let dir = &temp.path().join("repo");
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    std::fs::write(
        dir.join(".ariki.toml"),
        "[checks]\nrequired_sast='opengrep'\n",
    )
    .unwrap();
    std::fs::write(dir.join(".opengrep.yml"), "rules: []").unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "test: rules"]);
    scanner(
        &temp.path().join("opengrep"),
        r#"case "$*" in
      "scan --error --quiet --emacs --strict --config .opengrep.yml -- .") exit 0 ;;
      *) exit 2 ;;
    esac"#,
    );
    check(dir, &["ci", "--base", "HEAD"], true, "ariki ci");
}

#[test]
fn scanner_errors_are_never_clean_secret_scans() {
    let temp = tempfile::tempdir().unwrap();
    let dir = &temp.path().join("repo");
    let scanner_path = temp.path().join("gitleaks");
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    std::fs::write(dir.join("app.txt"), "original").unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "test: start"]);
    scanner(&scanner_path, "echo synthetic-output; exit 2");
    check(dir, &["ci", "--base", "HEAD"], false, "exit 2");
    check(
        dir,
        &["ci", "--base", "missing-branch"],
        false,
        "Cannot resolve the CI range",
    );
    scanner(
        &scanner_path,
        r#"sha=$(git rev-parse HEAD)
test "$2" = "--log-opts=$sha..$sha" || exit 2"#,
    );
    check(dir, &["ci", "--base", "HEAD"], true, "ariki ci");
    scanner(&scanner_path, "echo synthetic-output; exit 2");
    check(dir, &["ci", "--base", "HEAD"], false, "exit 2");
    std::fs::write(dir.join("app.txt"), "changed").unwrap();
    git(dir, &["add", "."]);
    for args in [&["check", "--stage"][..], &["check"][..]] {
        scanner(&scanner_path, "exit 0");
        check(dir, args, true, "ariki");
        scanner(&scanner_path, "echo synthetic-output; exit 2");
        check(dir, args, false, "exit 2");
        scanner(&scanner_path, "echo synthetic-output; exit 1");
        check(dir, args, false, "gitleaks");
    }
}

fn fixture() -> tempfile::TempDir {
    let t = tempfile::tempdir().unwrap();
    let dir = &t.path().join("repo");
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    git(dir, &["commit", "-qm", "test: base", "--allow-empty"]);
    std::fs::write(
        dir.join(".ariki.toml"),
        "[checks]\nsecrets=false\ntest='echo ran >> ../project-runs'\n",
    )
    .unwrap();
    git(dir, &["add", "."]);
    git(dir, &["commit", "-qm", "test: change"]);
    t
}

fn digest(path: &Path) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))
}

fn provision(t: &Path, body: &str) -> String {
    let exe = t.join("checker");
    scanner(&exe, body);
    let file = t.join("policy.toml");
    std::fs::write(&file,format!("schema=1\n[[checks]]\nid='custom'\nprovider='external'\nexecutable='{}'\nsha256='{}'\ntimeout_seconds=1\n",exe.display(),digest(&exe))).unwrap();
    file.to_str().unwrap().to_owned()
}

const PASS: &str = r#"echo '{"status":"pass"}'"#;
const BLOCK: &str = r#"echo '{"status":"findings"}'; exit 1"#;

#[test]
fn rejected_policy_has_the_same_ci_range_fields_and_starts_no_steps() {
    let t = fixture();
    let d = t.path();
    let repo = d.join("repo");
    let file = provision(d, BLOCK);
    let out = Command::new(env!("CARGO_BIN_EXE_ariki"))
        .args(["ci", "--json", "--policy", &file, "--base", "HEAD~1"])
        .current_dir(&repo)
        .env("GIT_TRACE", "1")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["status"], "failed");
    assert_eq!(report["steps"], serde_json::json!([]));
    for key in ["base", "head"] {
        assert!(report[key].is_string());
        assert_eq!(report[key], report["policy"][key]);
    }
    assert!(!d.join("project-runs").exists());
}

#[test]
fn separate_policies_apply_to_same_project_before_ci_and_after_cache() {
    let t = fixture();
    let d = t.path();
    let repo = &d.join("repo");
    let file = provision(
        d,
        &format!(
            r#"test "$1" = --base && test "$2" = "$(git rev-parse HEAD~1)" && test "$3" = --head && test "$4" = "$(git rev-parse HEAD)" || exit 2
touch ../started
{PASS}"#
        ),
    );
    let ci = ["ci", "--policy", &file, "--base", "HEAD~1"];
    check(
        repo,
        &["policy", "--file", &file, "--explain", "--json"],
        true,
        "ready",
    );
    assert!(!d.join("started").exists());
    check(repo, &ci, true, "custom pass");
    assert!(d.join("started").exists());
    assert_eq!(
        std::fs::read_to_string(d.join("project-runs")).unwrap(),
        "ran\n"
    );
    let pin = digest(Path::new(&file));
    provision(d, BLOCK);
    check(repo, &ci, false, "custom findings");
    assert_eq!(
        std::fs::read_to_string(d.join("project-runs")).unwrap(),
        "ran\n"
    );
    check(
        repo,
        &[
            "policy",
            "--file",
            &file,
            "--base",
            "HEAD~1",
            "--policy-sha256",
            &pin,
        ],
        false,
        "policy digest mismatch",
    );
    check(
        repo,
        &["policy", "--file", &file, "--base", "HEAD~1", "--json"],
        false,
        "blocking_findings",
    );
}

#[test]
fn refuses_untrusted_inputs_and_empty_ranges() {
    let t = fixture();
    let d = t.path();
    let repo = &d.join("repo");
    let file = provision(d, PASS);
    let explain = ["policy", "--file", &file, "--explain"];
    let range = ["policy", "--file", &file, "--base", "work"];
    check(repo, &range, false, "empty or invalid");
    git(repo, &["checkout", "-q", "--detach", "HEAD~1"]);
    check(repo, &range, false, "empty or invalid");
    git(repo, &["checkout", "-q", "work"]);
    std::fs::write(
        repo.join(".git/shallow"),
        Command::new("git")
            .args(["rev-parse", "HEAD~1"])
            .current_dir(repo)
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    check(
        repo,
        &["policy", "--file", &file, "--base", "HEAD~1"],
        false,
        "complete history",
    );
    scanner(&d.join("checker"), BLOCK);
    check(repo, &explain, false, "digest_mismatch");
    std::fs::rename(d.join("checker"), repo.join("local")).unwrap();
    check(repo, &explain, false, "missing_file");
    symlink(repo.join("local"), d.join("checker")).unwrap();
    check(repo, &explain, false, "unsafe_path");
    std::fs::write(&file, "schema=1\nchecks=[]").unwrap();
    check(repo, &explain, false, "invalid policy requirements");
    std::fs::write(&file, "schema=1\nchecks=[]\nunknown='synthetic-output'").unwrap();
    check(repo, &explain, false, "invalid policy schema");
}

#[test]
fn rejects_unreliable_results_without_logging_payloads() {
    let t = fixture();
    let d = t.path();
    for (script, reason) in [
        ("echo synthetic-output", "invalid_output"),
        (
            r#"echo '{"status":"pass","extra":"synthetic-output"}'"#,
            "invalid_output",
        ),
        (r#"echo '{"status":"pass"}'; exit 1"#, "invalid_result"),
        ("head -c 4097 /dev/zero", "oversized_output"),
        ("echo synthetic-output >&2; kill -TERM $$", "terminated"),
        ("sleep 10", "timeout"),
    ] {
        let file = provision(d, script);
        check(
            &d.join("repo"),
            &["policy", "--file", &file, "--base", "HEAD~1", "--json"],
            false,
            reason,
        );
    }
}

#[test]
fn requires_verified_rules_and_clean_scanner_diagnostics() {
    let t = fixture();
    let d = t.path();
    let repo = &d.join("repo");
    let rules = d.join("rules.toml");
    std::fs::write(&rules, "test").unwrap();
    for (script, reason) in [
        ("echo synthetic-output >&2", "scanner_diagnostic"),
        ("exit 10", "blocking_findings"),
        ("exit 1", "scanner_failed"),
    ] {
        let file = provision(d, script);
        let policy = std::fs::read_to_string(&file)
            .unwrap()
            .replace("external", "gitleaks");
        std::fs::write(
            &file,
            format!(
                "{policy}rules='{}'\nrules_sha256='{}'\n",
                rules.display(),
                digest(&rules)
            ),
        )
        .unwrap();
        check(
            repo,
            &["policy", "--file", &file, "--base", "HEAD~1"],
            false,
            reason,
        );
    }
    std::fs::write(&rules, "modified").unwrap();
    check(
        repo,
        &[
            "policy",
            "--file",
            d.join("policy.toml").to_str().unwrap(),
            "--explain",
        ],
        false,
        "digest_mismatch",
    );
}

#[test]
fn health_ratchets_use_the_branch_point_and_require_fresh_measurements() {
    let temp = tempfile::tempdir().unwrap();
    git_path::link(temp.path());
    let dir = &temp.path().join("repo");
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    let policy = "[gate]\nprogressive_score=true\nprogressive_complexity=true\nprogressive_maintainability_min=60\n";
    std::fs::write(dir.join(".ariki.toml"), policy).unwrap();
    let commit = |text| {
        std::fs::write(dir.join("sample.py"), text).unwrap();
        git(dir, &["add", "."]);
        git(dir, &["commit", "-qm", "test: sample"]);
    };
    commit("def sample(): return 1\n");
    git(dir, &["branch", "target"]);
    commit("def sample(): return 2\n");
    git(dir, &["switch", "-q", "target"]);
    commit("def sample(): return 3\n");
    git(dir, &["switch", "-q", "work"]);
    let fork = Command::new("git")
        .args(["rev-parse", "HEAD~1"])
        .current_dir(dir)
        .output()
        .unwrap()
        .stdout;
    let fork = String::from_utf8(fork).unwrap();
    scanner(&temp.path().join("gitleaks"), "exit 0");
    let km = temp.path().join("km");
    let ci = |ok, msg| check(dir, &["ci", "--base", "target"], ok, msg);
    ci(false, "requires Kimün");
    let install = |cc, mi| {
        scanner(
            &km,
            &format!(
                r#"case "$1" in
score)
  echo synthetic-output >&2
  test "$3" = "{}" || exit 2
  echo '{{"git_ref":"'"$3"'","before":{{"grade":"C","score":70,"files":1}},"after":{{"grade":"C","score":71,"files":1}}}}' ;;
cogcom)
  value=18
  grep -q 'return 2' sample.py && value={cc}
  echo '[{{"path":"sample.py","functions":[{{"name":"sample","complexity":'"$value"'}}]}}]' ;;
miv)
  value=50
  grep -q 'return 2' sample.py && value={mi}
  echo '[{{"path":"sample.py","mi_score":'"$value"'}}]' ;;
*) exit 0 ;;
esac"#,
                fork.trim()
            ),
        )
    };
    install(17, 51);
    ci(true, "target B (inherited)");
    install(19, 51);
    ci(false, "complexity");
    install(17, 49);
    ci(false, "maintainability");
    scanner(&km, "echo '{}'");
    ci(false, "Invalid km");
}

#[test]
fn measured_files_must_remain_visible_unless_deleted() {
    let temp = tempfile::tempdir().unwrap();
    git_path::link(temp.path());
    let dir = &temp.path().join("repo");
    std::fs::create_dir(dir).unwrap();
    git(dir, &["init", "-q", "-b", "work"]);
    std::fs::write(
        dir.join(".ariki.toml"),
        "[gate]\nprogressive_complexity=true\nprogressive_maintainability_min=60\n",
    )
    .unwrap();
    std::fs::write(dir.join("keep.py"), "a = 1\n").unwrap();
    std::fs::write(dir.join("old name.py"), "def example(): return 2\n").unwrap();
    let commit = || {
        git(dir, &["add", "."]);
        git(dir, &["commit", "-qm", "test: coverage"]);
    };
    commit();
    git(dir, &["branch", "base"]);
    scanner(&temp.path().join("gitleaks"), "exit 0");
    scanner(
        &temp.path().join("km"),
        r#"
case "$1" in
    cogcom) metric='"functions":[]' ;;
    miv) metric='"mi_score":80' ;;
    *) exit 0 ;;
esac
printf '[{"path":"keep.py",%s}' "$metric"
for path in 'old name.py' 'new name.py'; do
    if test -f "$path" && ! grep -qs "$1" omit.txt; then
        printf ',{"path":"%s",%s}' "$path" "$metric"
    fi
done
echo ']'
"#,
    );
    let ci = |ok, msg| check(dir, &["ci", "--base", "base"], ok, msg);
    let omit = dir.join("omit.txt");
    std::fs::write(&omit, "cogcom").unwrap();
    commit();
    ci(false, "Missing complexity measurement for \"old name.py\"");
    std::fs::write(&omit, "miv").unwrap();
    commit();
    ci(false, "Missing maintainability measurement");
    git(dir, &["mv", "old name.py", "new name.py"]);
    commit();
    ci(
        false,
        "Missing maintainability measurement for \"new name.py\"",
    );
    std::fs::remove_file(&omit).unwrap();
    commit();
    ci(true, "ariki ci");
    std::fs::remove_file(dir.join("new name.py")).unwrap();
    commit();
    ci(true, "ariki ci");
}
