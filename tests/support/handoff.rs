use super::{Repo, Value, json};

fn fixture() -> (Repo, Value) {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    assert!(repo.git(&["init", "-q", "-b", "main"]).status.success());
    assert!(
        repo.git(&["commit", "--allow-empty", "-qm", "start"])
            .status
            .success()
    );
    let id = String::from_utf8(repo.git(&["rev-parse", "HEAD"]).stdout).unwrap();
    let id = id.trim();
    let data = json!({"schema_version":1,"status":"passed","head":id,"base":id,"steps":[{"name":"PRIVATE","status":"passed","tool":null,"seconds":0.1,"cached":false}],"skipped":[],"policy":null});
    (repo, data)
}

fn check(repo: &Repo, data: &str, base: &str, code: i32) -> Value {
    let out = repo.run(&["ariki", "handoff", "--base", base, "--json"], Some(data));
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    assert!(out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("PRIVATE"));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["deployment"], "unknown");
    result
}

#[test]
fn tracks_both_revisions_and_dirty_state() {
    let (repo, mut data) = fixture();
    let old = data.to_string();
    assert_eq!(check(&repo, &old, "main", 0)["revisions"], "match");
    assert_eq!(check(&repo, &old, "missing", 2)["revisions"], "unknown");
    assert!(repo.git(&["checkout", "-qb", "topic"]).status.success());
    assert!(
        repo.git(&["commit", "--allow-empty", "-qm", "next"])
            .status
            .success()
    );
    assert_eq!(check(&repo, &old, "main", 1)["revisions"], "stale");
    let head = String::from_utf8(repo.git(&["rev-parse", "HEAD"]).stdout).unwrap();
    data["head"] = json!(head.trim());
    assert_eq!(
        check(&repo, &data.to_string(), "topic", 1)["revisions"],
        "stale"
    );
    assert_eq!(
        check(&repo, &data.to_string(), "main", 0)["revisions"],
        "match"
    );
    repo.write("new.txt", "untracked");
    assert_eq!(
        check(&repo, &data.to_string(), "main", 2)["revisions"],
        "unknown"
    );
}

#[test]
fn limits_input_and_rejects_unrecognized_evidence() {
    let (repo, data) = fixture();
    for (name, value) in [
        ("approval", json!(true)),
        ("head", json!("PRIVATE")),
        ("base", json!("0".repeat(40))),
        ("steps", json!([])),
        ("schema_version", json!(2)),
    ] {
        let mut record = data.clone();
        record[name] = value;
        assert_eq!(
            check(&repo, &record.to_string(), "main", 2)["reported_ci"],
            "unknown"
        );
    }
    for raw in [
        "{".into(),
        format!("{data}{}", " ".repeat(262144)),
        format!("{data}{data}"),
    ] {
        check(&repo, &raw, "main", 2);
    }
}

#[test]
fn never_promotes_incomplete_or_failed_results() {
    let (repo, mut data) = fixture();
    data["steps"][0]["status"] = json!("unavailable");
    assert_eq!(
        check(&repo, &data.to_string(), "main", 2)["reported_ci"],
        "inconsistent"
    );
    data["status"] = json!("incomplete");
    assert_eq!(
        check(&repo, &data.to_string(), "main", 2)["reported_ci"],
        "incomplete"
    );
    data["status"] = json!("failed");
    data["steps"][0]["status"] = json!("failed");
    assert_eq!(
        check(&repo, &data.to_string(), "main", 1)["reported_ci"],
        "failed"
    );
}

#[test]
fn surfaces_counts_without_copying_private_text() {
    let (repo, mut data) = fixture();
    data["steps"][0]["cached"] = json!(true);
    data["skipped"] = json!(["PRIVATE"]);
    let result = check(&repo, &data.to_string(), "main", 0);
    assert_eq!(result["cached_steps"], 1);
    assert_eq!(result["skipped_checks"], 1);
    let out = repo.run(
        &["ariki", "handoff", "--base", "main"],
        Some(&data.to_string()),
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("unverified") && !text.contains("PRIVATE"));
}

#[test]
fn accepts_actual_ci_reports_on_diverging_branches() {
    let (repo, bin) = super::scanner_repo();
    assert!(
        repo.git(&["checkout", "-qb", "target", "HEAD^"])
            .status
            .success()
    );
    assert!(
        repo.git(&["commit", "--allow-empty", "-qm", "test: advance target"])
            .status
            .success()
    );
    assert!(repo.git(&["checkout", "-q", "work"]).status.success());
    let path = format!("PATH={}", bin.display());
    let run = |code, status: &str, details: bool| {
        let mut cmd = vec![
            "env",
            &path,
            env!("CARGO_BIN_EXE_ariki"),
            "ci",
            "--strict",
            "--fresh",
            "--base",
            "target",
            "--json",
        ];
        if details {
            cmd.push("--health-details");
        }
        let out = repo.run(&cmd, None);
        assert_eq!(out.status.code(), Some(i32::from(code != 0)), "{out:?}");
        let raw = String::from_utf8(out.stdout).unwrap();
        let data: Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(data.get("health_checks").is_some(), details);
        let result = check(&repo, &raw, "target", code);
        assert_eq!(result["revisions"], "match");
        assert_eq!(result["reported_ci"], status);
        let traced = repo.run(
            &[
                "env",
                "GIT_TRACE=1",
                "ariki",
                "handoff",
                "--base",
                "target",
                "--json",
            ],
            Some(&raw),
        );
        assert_eq!(traced.status.code(), Some(code));
        assert_eq!(
            serde_json::from_slice::<Value>(&traced.stdout).unwrap(),
            result
        );
    };
    run(0, "passed", false);
    run(0, "passed", true);
    std::fs::remove_file(bin.join("semgrep")).unwrap();
    run(2, "incomplete", true);
    std::fs::remove_file(bin.join("km")).unwrap();
    std::os::unix::fs::symlink("/usr/bin/false", bin.join("km")).unwrap();
    run(1, "failed", true);
}

#[test]
fn unquoted_non_utf8_changes_never_look_clean() {
    let (repo, data) = fixture();
    assert!(
        repo.git(&["config", "core.quotePath", "false"])
            .status
            .success()
    );
    let object = repo.git(&["hash-object", "-w", "--stdin"]);
    assert!(object.status.success());
    let hash = String::from_utf8(object.stdout).unwrap();
    let record = format!("100644 {}\t\"bad\\377.py\"\n", hash.trim());
    let out = repo.run(&["git", "update-index", "--index-info"], Some(&record));
    assert!(out.status.success());
    assert_eq!(
        check(&repo, &data.to_string(), "main", 2)["revisions"],
        "unknown"
    );
}
