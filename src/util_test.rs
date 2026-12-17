use super::*;

#[test]
fn cap_says_what_it_hid() {
    let text = (1..=5)
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        cap(&text, 2),
        "1\n2\n… 3 more lines (run the check yourself for the full list)"
    );
}

#[test]
fn parses_short_format() {
    let kv = parse_kv("score-diff ref:HEAD before:91.69 delta:+0.00 grade:A");
    assert_eq!(kv["delta"], "+0.00");
    assert_eq!(kv["grade"], "A");
}

#[test]
fn missing_program_is_127() {
    assert_eq!(run(&["no-such-program-ariki"], Path::new("."), 5).code, 127);
}

#[test]
fn project_commands_leave_gits_hook_environment_behind() {
    let command = project_command("just test", Path::new("."));
    let removed: Vec<_> = command
        .get_envs()
        .filter(|(_, value)| value.is_none())
        .map(|(key, _)| key.to_string_lossy().into_owned())
        .collect();
    for var in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE"] {
        assert!(removed.iter().any(|r| r == var), "{var} must be removed");
    }
}

#[test]
fn git_queries_keep_warnings_out_of_paths() {
    let cwd = Path::new(".");
    let alias = "alias.fixture=!echo 'my file.rs' && echo warning >&2";
    assert_eq!(git(&["-c", alias, "fixture"], cwd), "my file.rs");
    let report = run(&["git", "-c", alias, "fixture"], cwd, 5);
    assert!(report.ok() && report.text.contains("warning"));
    assert!(git(&["-c", "alias.fail=!echo partial && exit 1", "fail"], cwd).is_empty());
}

#[test]
fn git_queries_accept_stdin_and_preserve_failure_status() {
    let cwd = Path::new(".");
    let echo = ["-c", "alias.fixture=!cat && echo warning >&2", "fixture"];
    let out = git_output(&echo, cwd, Some("first\nsecond\n"), 5);
    assert!(out.ok());
    assert_eq!(out.text, "first\nsecond");
    let fail = ["-c", "alias.fixture=!echo warning >&2 && exit 3", "fixture"];
    let failed = git_output(&fail, cwd, None, 5);
    assert_eq!(failed.code, 3);
    assert!(failed.text.is_empty());
}
