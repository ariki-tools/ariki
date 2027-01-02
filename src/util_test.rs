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
fn parsed_output_ignores_warnings_but_keeps_them_on_failure() {
    let sh = |script| run_data(&["sh", "-c", script], Path::new("."), None, 5).text;
    assert_eq!(sh("echo '{}'; echo 'warning: shallow' >&2"), "{}");
    let failed = sh("echo verdict; echo 'warning: shallow' >&2; exit 1");
    assert_eq!(failed, "warning: shallow\nverdict");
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
    let output = git_output(&["-c", alias, "fixture"], cwd, 5);
    assert!(output.ok() && output.text == "my file.rs");
    let piped = git_with(&["hash-object", "--stdin"], cwd, Some("hello\n"), 5);
    let expected = git(
        &[
            "-c",
            "alias.hello=!echo hello | git hash-object --stdin",
            "hello",
        ],
        cwd,
    );
    assert!(piped.ok() && !expected.is_empty());
    assert_eq!(piped.text, expected);
    let report = run(&["git", "-c", alias, "fixture"], cwd, 5);
    assert!(report.ok() && report.text.contains("warning"));
    let fail_alias = "alias.fail=!echo partial && echo err >&2 && exit 1";
    assert!(git(&["-c", fail_alias, "fail"], cwd).is_empty());
    let failed = git_output(&["-c", fail_alias, "fail"], cwd, 5);
    assert!(!failed.ok() && failed.text == "partial");
}

#[test]
fn git_queries_accept_stdin_and_preserve_failure_status() {
    let cwd = Path::new(".");
    let echo = ["-c", "alias.fixture=!cat && echo warning >&2", "fixture"];
    let out = git_with(&echo, cwd, Some("first\nsecond\n"), 5);
    assert!(out.ok());
    assert_eq!(out.text, "first\nsecond");
    let fail = ["-c", "alias.fixture=!echo warning >&2 && exit 3", "fixture"];
    let failed = git_with(&fail, cwd, None, 5);
    assert_eq!(failed.code, 3);
    assert!(failed.text.is_empty());
}

#[test]
fn nul_records_preserve_the_first_path_verbatim() {
    let files = " copy.py\0end \0";
    assert_eq!(finish(Some(0), files.into(), "git", 10).text, files);
    assert_eq!(finish(Some(0), " rev\n".into(), "git", 10).text, "rev");
}

#[test]
fn invalid_git_diagnostics_cannot_turn_into_a_clean_search() {
    let cmd = command(
        &[
            "sh",
            "-c",
            r"printf 'ok.py\000'; printf 'error: unreadable \377\n' >&2",
        ],
        None,
        false,
    );
    let out = feed(cmd, "git", None, 5, Capture::GitSearch);
    assert_eq!(out.code, 2);
    assert!(out.text.is_empty());
}

#[test]
fn bytes_come_whole_or_not_at_all() {
    let here = Path::new(".");
    let sh = |script: &str, secs| run_bytes(&["sh", "-c", script], here, secs);
    assert_eq!(sh(r"printf 'caf\351\0'", 10).unwrap(), b"caf\xe9\0");
    for script in [
        "echo partial; echo warning >&2",
        r"printf '\351' >&2",
        "echo x; exit 3",
    ] {
        assert_eq!(sh(script, 10), None, "{script}");
    }
    assert_eq!(sh("exec sleep 5", 0), None);
    assert_eq!(run_bytes(&["no-such-tool-here"], here, 10), None);
}
