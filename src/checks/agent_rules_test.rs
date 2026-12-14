use super::*;
use std::process::Command;

#[test]
fn reads_the_array_before_the_summary() {
    let out = r#"[{"file":"a.ts","ruleId":"x"}]
Error: 1 error(s) found in code."#;
    assert_eq!(matches(out).len(), 1);
    assert!(matches("Error: cannot parse").is_empty());
}

#[test]
fn ast_grep_accepts_every_rule() {
    let docs: Vec<&str> = RULES.split("\n---\n").collect();
    assert!(docs.len() >= 20);
    for doc in &docs {
        assert!(doc.contains("id: ") && doc.contains("language: ") && doc.contains("rule:"));
    }
    if which("ast-grep") {
        let dir = tempfile::tempdir().unwrap();
        let out = run(
            &["ast-grep", "scan", "--inline-rules", RULES, "."],
            dir.path(),
            60,
        );
        assert!(!out.text.contains("Cannot parse"), "{}", out.text);
    }
}

fn git(dir: &Path, args: &[&str]) {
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

#[test]
fn only_new_mistakes_count() {
    if !which("ast-grep") {
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    git(root, &["init", "-q"]);
    std::fs::write(root.join("a.ts"), "function old() { debugger }\n").unwrap();
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "init"]);
    let files = vec!["a.ts".to_string()];
    let ts = "function old() { debugger }\nit.only(\"new\", () => {})\ntry { f() } catch (e) {}\nit.skip(\"later\", () => {})\n";
    std::fs::write(root.join("a.ts"), ts).unwrap();
    let res = agent_rules(root, &files, Source::Worktree);
    let problems = res.problems.join("\n");
    assert!(
        problems.contains("a.ts:2") && problems.contains("focused-test"),
        "{problems}"
    );
    assert!(
        problems.contains("a.ts:3") && problems.contains("swallowed-error"),
        "{problems}"
    );
    assert!(
        !problems.contains("a.ts:1"),
        "the old debugger is not this change's: {problems}"
    );
    assert!(
        res.notes.join("\n").contains("skipped-test"),
        "warnings inform"
    );
}
