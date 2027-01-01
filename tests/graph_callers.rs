//! Caller evidence is name-based. An incomplete scan cannot establish absence.
#[path = "support/git_path.rs"]
mod git_path;

use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::process::{Command, Output};

struct Repo(tempfile::TempDir);

impl Repo {
    fn new() -> Self {
        let repo = Self(tempfile::tempdir().unwrap());
        fs::create_dir(repo.0.path().join("bin")).unwrap();
        fs::create_dir(repo.0.path().join("repo")).unwrap();
        git_path::link(&repo.0.path().join("bin"));
        repo.git(&["init", "-q"]);
        repo
    }

    fn command(&self, program: &str) -> Command {
        let root = self.0.path();
        let mut cmd = Command::new(program);
        Command::env_clear(&mut cmd);
        Command::envs(
            &mut cmd,
            [
                ("HOME", root),
                ("PATH", &root.join("bin")),
                ("GIT_CEILING_DIRECTORIES", root),
            ],
        );
        Command::env(&mut cmd, "GIT_CONFIG_NOSYSTEM", "1");
        cmd.current_dir(root.join("repo"));
        cmd
    }

    fn git(&self, args: &[&str]) {
        let out = self.command("git").args(args).output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.path().join("repo").join(file), text).unwrap();
    }

    fn scanner(&self, body: &str) {
        let path = self.0.path().join("bin/ast-grep");
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).unwrap();
    }

    fn run(&self, json: bool) -> Output {
        let mut cmd = self.command(env!("CARGO_BIN_EXE_ariki"));
        cmd.args(["graph", "callers", "private_probe"]);
        if json {
            cmd.arg("--json");
        }
        cmd.output().unwrap()
    }

    fn report(&self, status: &str, batches: [usize; 2], counts: Option<[usize; 2]>) {
        let out = self.run(true);
        assert_eq!(out.status.success(), status == "complete", "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            value,
            json!({
                "schema_version": 1, "status":status, "evidence":"name_only",
                "candidate_calls":counts.map(|n| n[0]),
                "matching_definitions":counts.map(|n| n[1]),
                "batches_completed":batches[0], "batches_total":batches[1]
            })
        );
    }

    fn incomplete(&self) {
        let out = self.run(false);
        assert!(!out.status.success(), "{out:?}");
        let text = format!(
            "{} {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
        .to_lowercase();
        assert!(!text.trim().is_empty());
        for phrase in [
            "no calls",
            "no matches",
            "no candidates",
            "no candidate calls",
            "private_stderr",
        ] {
            assert!(!text.contains(phrase), "{text}");
        }
    }

    fn candidates(&self) {
        let out = self.run(false);
        assert!(out.status.success(), "{out:?}");
        assert!(
            String::from_utf8_lossy(&out.stdout)
                .to_lowercase()
                .contains("candidate")
        );
    }
}

#[test]
fn scanner_absence_is_not_a_negative_answer() {
    let repo = Repo::new();
    repo.write("private.py", "private_probe()\n");
    let out = repo.run(true);
    assert!(!out.status.success());
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let total = value["batches_total"].as_u64().unwrap();
    assert!(total <= 1);
    repo.report("unavailable", [0, total as usize], None);
    repo.incomplete();
}

#[test]
fn no_selected_files_and_no_ast_matches_are_both_complete() {
    let repo = Repo::new();
    repo.scanner("exit 0");
    repo.git(&["config", "submodule.recurse", "true"]);
    repo.write("other.py", "other_symbol()\n");
    repo.write("note.txt", "private_probe()\n");
    repo.report("complete", [0, 0], Some([0, 0]));
    repo.write("private.py", "# private_probe\n");
    repo.report("complete", [1, 1], Some([0, 0]));
}

const CALL: &str = r#"echo '{"ruleId":"call","file":"private.py","range":{"start":{"line":0},"end":{"line":0}},"metaVariables":{"single":{"N":{"text":"private_probe"}}}}'"#;

#[test]
fn failed_or_malformed_batches_discard_even_valid_prefixes() {
    let repo = Repo::new();
    repo.write("private.py", "private_probe()\n");
    for ending in [
        "echo private_stderr >&2; exit 3",
        "echo invalid_json",
        r#"echo '{"ruleId":"call","file":"private.py"}'"#,
        r#"echo '{"ruleId":"call","file":"other.py","range":{"start":{"line":0}},"metaVariables":{"single":{"N":{"text":"private_probe"}}}}'"#,
    ] {
        repo.scanner(&format!("{CALL}\n{ending}"));
        repo.report("unavailable", [0, 1], None);
        repo.incomplete();
    }
}

#[test]
fn scanner_warnings_do_not_corrupt_the_stream() {
    let repo = Repo::new();
    repo.write("private.py", "private_probe()\n");
    repo.scanner(&format!("echo private_stderr >&2\n{CALL}"));
    repo.report("complete", [1, 1], Some([1, 0]));
    repo.candidates();
}

#[test]
fn second_batch_failure_keeps_only_completed_evidence() {
    let repo = Repo::new();
    for index in 0..401 {
        repo.write(&format!("unit{index:03}.py"), "private_probe()\n");
    }
    repo.scanner(r#"while [ "$#" -gt 0 ] && [ "$1" != "--" ]; do shift; done
[ "$#" -gt 0 ] || exit 4
shift
[ "$#" -eq 400 ] || exit 3
printf '{"ruleId":"call","file":"%s","range":{"start":{"line":0},"end":{"line":0}},"metaVariables":{"single":{"N":{"text":"private_probe"}}}}\n' "$1""#);
    repo.report("partial", [1, 2], Some([1, 0]));
    repo.incomplete();
}

#[test]
fn real_homonyms_across_tracked_and_untracked_files_are_candidates() {
    let Some(tool) = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("ast-grep"))
        .find(|path| path.is_file())
    else {
        assert!(std::env::var_os("CI").is_none(), "CI requires ast-grep");
        return;
    };
    let repo = Repo::new();
    symlink(tool, repo.0.path().join("bin/ast-grep")).unwrap();
    repo.write(".gitignore", "ignored.py\ntracked.py\n");
    repo.write("tracked.py", "def private_probe():\n    return 1\n");
    repo.git(&["add", "-f", "--", "tracked.py"]);
    repo.write("untracked.py", "def private_probe():\n    return 2\n");
    repo.write("use.py", "private_probe()\nother.private_probe()\nobj.()\n");
    repo.write("ignored.py", "private_probe()\n");
    repo.report("complete", [1, 1], Some([2, 2]));
    repo.candidates();
}

#[test]
fn qualified_names_are_not_valid_negative_answers() {
    let repo = Repo::new();
    repo.scanner("exit 0");
    repo.write("sample.py", "other.private_probe()\n");
    for name in [
        "other.private_probe",
        "Foo::parse",
        "value=",
        "parse()",
        "save!",
        "$parse",
        "café",
    ] {
        let out = repo
            .command(env!("CARGO_BIN_EXE_ariki"))
            .args(["graph", "callers", name, "--json"])
            .output()
            .unwrap();
        let result: Value = serde_json::from_slice(&out.stdout).unwrap();
        let valid = matches!(name, "save!" | "$parse" | "café");
        assert_eq!(out.status.success(), valid);
        assert_eq!(
            result["status"],
            if valid { "complete" } else { "unavailable" }
        );
    }
}

#[test]
fn invalid_encoding_cannot_turn_into_an_empty_batch() {
    let repo = Repo::new();
    repo.scanner("exit 0");
    fs::write(
        repo.0.path().join("repo/broken.py"),
        b"private_probe()\n\xff",
    )
    .unwrap();
    repo.report("unavailable", [0, 1], None);
}

#[test]
fn git_read_errors_do_not_hide_behind_other_matches() {
    let repo = Repo::new();
    repo.scanner("exit 0");
    repo.write("good.py", "private_probe()\n");
    repo.write("unreadable.py", "private_probe()\n");
    let file = repo.0.path().join("repo/unreadable.py");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(file).is_err() {
        repo.report("unavailable", [0, 0], None);
    }
}

#[test]
fn git_trace_is_not_a_path_or_an_error() {
    let repo = Repo::new();
    repo.write("private.py", "private_probe()\n");
    repo.scanner(CALL);
    let mut cmd = repo.command(env!("CARGO_BIN_EXE_ariki"));
    cmd.envs([("GIT_TRACE", "1")]);
    let out = cmd
        .args(["graph", "callers", "private_probe", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success() && out.stderr.is_empty(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["candidate_calls"], 1);
}

#[test]
fn inaccessible_untracked_directory_invalidates_selection() {
    let repo = Repo::new();
    repo.scanner("exit 0");
    let folder = repo.0.path().join("repo/hidden");
    fs::create_dir(&folder).unwrap();
    repo.write("hidden/private.py", "private_probe()\n");
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read_dir(&folder).is_err() {
        repo.report("unavailable", [0, 0], None);
        repo.write("visible.py", "private_probe()\n");
        repo.report("unavailable", [0, 0], None);
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).unwrap();
}
