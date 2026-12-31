use super::*;
use std::process::Command;

fn git_in(dir: &Path, args: &[&str]) {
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
    assert!(ok);
}

fn config(test: &str) -> Config {
    let mut cfg = Config::default();
    cfg.checks.secrets = false;
    cfg.checks.test = test.into();
    cfg.gate.fail_below = "F--".into();
    cfg
}

fn step(name: &str, outcome: Outcome) -> Step {
    Step {
        name: name.into(),
        outcome,
        seconds: 0.2,
    }
}

#[test]
fn unavailable_is_distinct_from_passing_and_failure_takes_precedence() {
    let mut report = Report {
        base: "base".into(),
        head: "a123".into(),
        cached: true,
        steps: vec![
            step("health", Outcome::Passed),
            step("secrets", Outcome::Unavailable("gitleaks")),
        ],
    };
    assert!(!report.ok() && !report.failed());
    let output = render(&report);
    assert!(output.starts_with("ariki ci a123: incomplete"));
    assert!(output.contains("✓ health"));
    assert!(output.contains("unavailable (gitleaks not found on PATH)"));
    assert!(!output.contains("✓ secrets"));
    report
        .steps
        .push(step("test", Outcome::Failed("boom".into())));
    assert!(report.failed() && !report.ok());
    assert!(render(&report).starts_with("ariki ci a123: FAILED"));
}

#[test]
fn incomplete_clears_only_ci_status_and_preserves_real_failures() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    let path = crate::util::state_dir(root).join("status.json");
    let status = || crate::util::read_json(&path);
    gates::save_status(root, "stage", &Findings::default(), now());
    remember(root, &[step("health", Outcome::Passed)], now());
    assert_eq!(status()["ci"]["ok"], true);
    let mut steps = vec![step("health", Outcome::Unavailable("km"))];
    remember(root, &steps, now());
    assert!(status().get("ci").is_none());
    assert_eq!(status()["stage"]["ok"], true);
    steps.push(step("lint", Outcome::Failed("bad".into())));
    remember(root, &steps, now());
    assert_eq!(status()["ci"]["ok"], false);
    assert_eq!(status()["ci"]["problems"], 1);
}

#[test]
fn old_incomplete_or_corrupt_passes_are_not_reused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.json");
    let passed = step("health", Outcome::Passed);
    cache::save(&path, &[passed]);
    assert_eq!(cache::passed(&path).unwrap()[0].outcome, Outcome::Passed);
    let mut data = crate::util::read_json(&path);
    data["version"] = serde_json::Value::Null;
    std::fs::write(&path, data.to_string()).unwrap();
    assert!(cache::passed(&path).is_none());
    data["version"] = serde_json::json!(2);
    data["steps"][0]["ok"] = serde_json::Value::Bool(false);
    std::fs::write(&path, data.to_string()).unwrap();
    assert!(cache::passed(&path).is_none());
}

#[test]
fn reuse_requires_every_project_step_even_when_named_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.json");
    let mut cfg = config("true");
    cfg.checks.lint = "lint".into();
    cfg.ci.steps = vec!["secrets".into(), "secrets".into()];
    let reuse = || reuse::load(dir.path(), &cfg, "base", "head", &path);
    let mut passed =
        ["health", "lint", "test", "secrets", "secrets"].map(|name| step(name, Outcome::Passed));
    cache::save(&path, &passed);
    let hit = reuse().unwrap();
    assert_eq!(hit.len(), passed.len());
    assert_eq!(hit[3].name, "secrets");
    assert_eq!(hit[4].name, "secrets");
    for count in 1..passed.len() {
        cache::save(&path, &passed[..count]);
        assert!(reuse().is_none());
    }
    passed.swap(1, 2);
    cache::save(&path, &passed);
    assert!(reuse().is_none());
}

#[test]
fn blank_extra_steps_keep_their_position_and_disable_reuse() {
    let mut cfg = config("");
    cfg.ci.steps = vec!["  true  ".into(), " \t ".into()];
    let steps = plan::plan(&cfg, "base", "head");
    assert!(matches!(&steps[0].1, plan::Check::Command(cmd) if cmd == "  true  "));
    let (name, check) = &steps[1];
    assert_eq!(name, "ci.steps[1]");
    assert!(matches!(check, plan::Check::Command(cmd) if cmd == " \t "));
    assert!(!reuse::can_read(&cfg, false));
    assert!(!reuse::can_save(&cfg));
}

#[test]
fn runs_caches_and_refuses_dirty_trees() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("a.txt"), "a").unwrap();
    git_in(root, &["add", "."]);
    git_in(root, &["commit", "-q", "-m", "chore: a"]);
    let cfg = config("echo boom; exit 3");
    let failed = run_ci(root, &cfg, "HEAD", false).unwrap();
    assert!(!failed.ok() && !failed.cached);
    assert!(render(&failed).contains("[test]\nboom"));
    let cfg = config("true");
    let measured = crate::util::which("km");
    let first = run_ci(root, &cfg, "HEAD", false).unwrap();
    assert!(!first.failed());
    assert_eq!(first.ok(), measured);
    let (next, observations) = run_observed(root, &cfg, "HEAD", false, None).unwrap();
    assert_eq!(next.cached, measured);
    assert_eq!(
        serde_json::to_value(observations).unwrap(),
        serde_json::json!([])
    );
    assert!(!run_ci(root, &cfg, "HEAD", true).unwrap().cached);
    std::fs::write(root.join("b.txt"), "b").unwrap();
    assert!(run_ci(root, &cfg, "HEAD", false).is_err());
}

#[test]
fn a_new_head_after_policy_cannot_start_tasks_or_record_a_pass() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: checked"]);
    let checked = git(&["rev-parse", "HEAD"], root);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: later"]);
    gates::save_status(root, "ci", &Findings::default(), now());
    let cfg = config("echo ran > project-runs");
    let err = run_ci_at(root, &cfg, &checked, &checked).err().unwrap();
    assert_eq!(err, "HEAD changed during CI");
    assert!(!root.join("project-runs").exists());
    let status = crate::util::state_dir(root).join("status.json");
    assert!(crate::util::read_json(&status).get("ci").is_none());
}

#[test]
fn a_project_command_that_moves_head_cannot_record_a_pass() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: start"]);
    let (base, head) = snapshot(root, "HEAD").unwrap();
    let tree = git(&["rev-parse", "HEAD^{tree}"], root);
    let cfg = config(
        "git -c user.name=t -c user.email=t@example.org commit --allow-empty -qm 'chore: move'",
    );
    let path = cache::path(root, &tree, &base, fingerprint::fingerprint(root, &cfg));
    gates::save_status(root, "ci", &Findings::default(), now());
    let error = run_ci(root, &cfg, "HEAD", false).err().unwrap();
    assert_eq!(error, "HEAD changed during CI");
    assert_ne!(git(&["rev-parse", "HEAD"], root), head);
    assert!(!path.exists());
    let status = crate::util::state_dir(root).join("status.json");
    assert!(crate::util::read_json(&status).get("ci").is_none());
}

#[test]
fn a_cached_pass_cannot_replace_a_required_scan() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: start"]);
    let mut cfg = config("true");
    let tree = git(&["rev-parse", "HEAD^{tree}"], root);
    let path = cache::path(root, &tree, "HEAD", 0);
    cache::save(
        &path,
        &[
            step("health", Outcome::Passed),
            step("test", Outcome::Passed),
        ],
    );
    assert!(reuse::load(root, &cfg, "HEAD", "HEAD", &path).is_some());
    cfg.checks.required_sast = Some(crate::config::Scanner::Semgrep);
    let report = run_ci(root, &cfg, "HEAD", false).unwrap();
    assert!(!report.cached && report.failed());
    assert!(render(&report).contains("needs project rules"));
}

#[test]
fn json_keeps_cached_steps_distinct_without_command_text_or_logs() {
    let mut cfg = Config::default();
    cfg.checks.secrets = true;
    cfg.ci.steps = vec!["echo private".into()];
    let report = Report {
        base: "base".into(),
        head: "head".into(),
        cached: true,
        steps: vec![
            step("health", Outcome::Passed),
            step("secrets", Outcome::Failed("private output".into())),
            step("echo private", Outcome::Passed),
        ],
    };
    let value = json_report(&report, &cfg);
    assert_eq!(value["status"], "failed");
    assert_eq!(value["steps"][1]["cached"], false);
    assert_eq!(value["steps"][2]["cached"], true);
    assert_eq!(value["steps"][2]["name"], "ci.steps[0]");
    assert!(!value.to_string().contains("private"));
}

#[test]
fn a_missing_tool_preserves_the_last_complete_cache_but_a_failure_invalidates_it() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache.json");
    cache::save(&path, &[step("health", Outcome::Passed)]);
    let mut incomplete = vec![step("health", Outcome::Unavailable("km"))];
    cache::save(&path, &incomplete);
    assert!(cache::passed(&path).is_some());
    incomplete.push(step("test", Outcome::Failed("regression".into())));
    cache::save(&path, &incomplete);
    assert!(cache::passed(&path).is_none());
}

#[test]
fn progressive_lint_cannot_reuse_an_earlier_tool_result() {
    let cfg = crate::config::parse("[gate]\nprogressive_lint = [\"rubocop\"]").unwrap();
    assert!(!reuse::can_save(&cfg));
}

#[test]
fn progressive_health_requires_fresh_evidence() {
    for option in [
        "progressive_score=true",
        "progressive_complexity=true",
        "progressive_maintainability_min=60",
    ] {
        let cfg = crate::config::parse(&format!("[gate]\n{option}")).unwrap();
        assert!(!super::reuse::can_save(&cfg));
        assert!(!super::reuse::can_read(&cfg, false));
    }
    assert!(crate::config::parse("[gate]\nprogressive_maintainability_min=101").is_err());
    assert!(!crate::config::Config::default().gate.progressive_health());
}

#[test]
fn a_policy_outside_the_tree_cannot_reuse_an_earlier_pass() {
    if !crate::util::which("km") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: start"]);
    assert!(run_ci(root, &config("true"), "HEAD", false).unwrap().ok());
    assert!(run_ci(root, &config("true"), "HEAD", false).unwrap().cached);
    let stricter = run_ci(root, &config("false"), "HEAD", false).unwrap();
    assert!(!stricter.cached && stricter.failed());
}

#[test]
fn changes_to_ignored_policy_during_ci_cannot_certify_the_original_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    git_in(root, &["commit", "--allow-empty", "-qm", "chore: start"]);
    std::fs::write(root.join(".git/info/exclude"), ".kimun.toml\n").unwrap();
    let cfg = config("touch .kimun.toml");
    for _ in 0..2 {
        let result = run_ci(root, &cfg, "HEAD", false);
        assert!(result.is_err_and(|message| message.contains("inputs changed")));
        std::fs::remove_file(root.join(".kimun.toml")).unwrap();
    }
}

fn check_invalidated_run(file: &str, message: &str) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git_in(root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join(".gitignore"), ".ariki.toml\n").unwrap();
    std::fs::write(root.join("tracked.txt"), "original").unwrap();
    git_in(root, &["add", "."]);
    git_in(root, &["commit", "-qm", "chore: start"]);
    let (base, head) = snapshot(root, "HEAD").unwrap();
    let tree = range::tree(root, &head).unwrap();
    let cfg = config(&format!("echo '# changed' > {file}"));
    let path = cache::path(root, &tree, &base, fingerprint::fingerprint(root, &cfg));
    gates::save_status(root, "ci", &Findings::default(), now());
    let result = run_ci(root, &cfg, "HEAD", false);
    assert!(result.is_err_and(|err| err.contains(message)), "{file}");
    assert!(!path.exists());
    let status = crate::util::state_dir(root).join("status.json");
    assert!(crate::util::read_json(&status).get("ci").is_none());
}

#[test]
fn invalidated_run_with_ignored_config() {
    check_invalidated_run(".ariki.toml", "inputs changed");
}

#[test]
fn invalidated_run_with_tracked_edit() {
    check_invalidated_run("tracked.txt", "uncommitted changes");
}
