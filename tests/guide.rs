//! Guide reports the next step without running the command it recommends.
#[path = "support/git_path.rs"]
mod git_path;

use serde_json::Value;
use std::fs;
use std::process::{Command, Output};

const TASKS: [&str; 5] = ["change", "resume", "history", "hooks", "impact"];
const FILE: &str = "private-file.txt";

struct Project(tempfile::TempDir);

impl Project {
    fn outside() -> Self {
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join("bin");
        fs::create_dir(&bin).unwrap();
        git_path::link(&bin);
        fs::create_dir(home.path().join("private-project")).unwrap();
        Self(home)
    }

    fn committed() -> Self {
        let project = Self::outside();
        project.git(&["init", "-q", "-b", "main", "--template="]);
        let config = "[checks]\ntest = '/usr/bin/touch private-command'\n";
        project.write(".ariki.toml", config);
        project.write(FILE, "first\n");
        project.git(&["add", "."]);
        project.git(&["commit", "-qm", "initial"]);
        project
    }

    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.path().join("private-project").join(file), text).unwrap();
    }

    fn command(&self, program: &str) -> Command {
        let home = self.0.path().canonicalize().unwrap();
        let mut command = Command::new(program);
        command
            .env_clear()
            .env("HOME", &home)
            .env("PATH", home.join("bin"))
            .env("GIT_CEILING_DIRECTORIES", &home)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("ARIKI_DATA_DIR", home.join("data"))
            .current_dir(home.join("private-project"));
        command
    }

    fn git(&self, args: &[&str]) {
        let output = self
            .command("git")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }

    fn guide(&self, args: &[&str]) -> Output {
        let output = self
            .command(env!("CARGO_BIN_EXE_ariki"))
            .arg("guide")
            .args(args)
            .output()
            .unwrap();
        let home = self.0.path();
        assert!(!home.join("data/ariki.db").exists());
        assert!(!home.join("private-project/private-command").exists());
        for stream in [&output.stdout, &output.stderr] {
            assert!(!String::from_utf8_lossy(stream).contains("private-"));
        }
        output
    }

    fn expect(&self, task: &str, state: &str, action: &str) -> String {
        let out = self.guide(&["--task", task, "--json"]);
        assert!(out.status.success(), "{out:?}");
        assert!(out.stderr.is_empty(), "{out:?}");
        let report: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report.as_object().unwrap().len(), 5);
        assert_eq!(report["schema"], 1);
        assert_eq!(report["task"], task);
        assert_eq!(report["state"], state);
        assert_eq!(report["action"], action);
        report["advice"].as_str().unwrap().to_owned()
    }
}

#[test]
fn default_guide_keeps_the_change_workflow() {
    let project = Project::outside();
    project.git(&["init", "-q", "--template="]);
    let advice = project.expect("change", "empty", "first_change");
    assert!(advice.contains("ariki check"));
    let plain = project.guide(&[]);
    assert!(plain.status.success());
    assert!(
        String::from_utf8(plain.stdout)
            .unwrap()
            .starts_with(&advice)
    );
    assert_eq!(
        project.guide(&["--json"]).stdout,
        project.guide(&["--task", "change", "--json"]).stdout
    );
    let clean = Project::committed().expect("change", "clean", "ci");
    assert!(clean.contains("ariki ci"));
}

#[test]
fn pending_changes_take_priority_over_a_previous_ci_report() {
    let project = Project::committed();
    project.write(FILE, "next\n");
    let work = project.expect("resume", "working", "check");
    assert!(work.contains("ariki check") && !work.contains("handoff"));
    project.git(&["add", FILE]);
    let staged = project.expect("resume", "staged", "check_stage");
    assert!(staged.contains("ariki check --stage") && !staged.contains("handoff"));
    project.write(FILE, "another edit\n");
    let both = project.expect("resume", "mixed", "review_diff");
    assert!(both.contains("git diff") && both.contains("git diff --cached"));
}

#[test]
fn hidden_untracked_changes_are_neither_a_clean_resume_nor_a_tracked_diff() {
    let project = Project::committed();
    project.git(&["config", "status.showUntrackedFiles", "no"]);
    project.write("private-untracked.rb", "true\n");
    for task in ["resume", "impact"] {
        let advice = project.expect(task, "working", "check");
        assert!(advice.contains("ariki check"));
    }
}

#[test]
fn clean_resume_distinguishes_revision_comparison_from_running_ci() {
    let advice = Project::committed().expect("resume", "clean", "compare_report");
    assert!(advice.contains("ariki handoff --base"));
    assert!(advice.contains("revision") && advice.contains("ariki ci --fresh --base BASE"));
}

#[test]
fn history_and_hooks_point_to_separate_diagnostics() {
    let project = Project::committed();
    let history = project.expect("history", "clean", "checkout_stats");
    assert!(history.contains("ariki stats --current-checkout"));
    assert!(history.contains("other worktrees"));
    let plain = project.guide(&["--task", "history"]);
    assert!(plain.status.success() && plain.stderr.is_empty());
    assert_eq!(String::from_utf8(plain.stdout).unwrap().trim(), history);
    let hooks = project.expect("hooks", "clean", "inspect_hooks");
    assert!(hooks.contains("ariki doctor --hooks"));
}

#[test]
fn impact_distinguishes_a_committed_range_from_pending_tracked_edits() {
    let project = Project::committed();
    let clean = project.expect("impact", "clean", "impact_base");
    assert!(clean.contains("ariki graph impact --base"));
    project.write(FILE, "next\n");
    let work = project.expect("impact", "working", "impact_head");
    assert!(work.contains("ariki graph impact") && !work.contains("--base"));
}

#[test]
fn untracked_files_need_status_even_when_a_tracked_file_changed() {
    let project = Project::committed();
    project.write(FILE, "new text\n");
    project.write("private-new.rb", "true\n");
    let work = project.expect("impact", "working", "check");
    assert!(work.contains("git status") && work.contains("ariki check"));
    project.git(&["add", FILE]);
    let mixed = project.expect("impact", "mixed", "review_diff");
    assert!(mixed.contains("git status") && mixed.contains("git diff --cached"));
    assert!(mixed.replace("git diff --cached", "").contains("git diff"));
}

#[test]
fn a_trailing_space_must_not_select_a_clean_sibling() {
    let clean = Project::committed();
    let dirty = Project::committed();
    dirty.write(FILE, "pending\n");
    let sibling = clean.0.path().join("private-project ");
    fs::rename(dirty.0.path().join("private-project"), &sibling).unwrap();
    clean.expect("resume", "clean", "compare_report");
    let out = clean
        .command(env!("CARGO_BIN_EXE_ariki"))
        .current_dir(sibling)
        .args(["guide", "--task", "resume", "--json"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("private-"));
}

#[test]
fn every_task_requires_a_repository_and_a_resolved_index() {
    let outside = Project::outside();
    let project = Project::committed();
    project.write(FILE, "left\n");
    project.git(&["commit", "-qam", "left"]);
    project.git(&["checkout", "-qb", "right", "HEAD~1"]);
    project.write(FILE, "right\n");
    project.git(&["commit", "-qam", "right"]);
    project.git(&["read-tree", "-m", "HEAD~1", "HEAD", "main"]);
    for task in TASKS {
        let open = outside.expect(task, "outside", "open_project");
        assert!(open.contains("git init"));
        let resolve = project.expect(task, "conflict", "resolve_conflicts");
        assert!(resolve.contains("git status"));
    }
}

#[test]
fn help_lists_tasks_and_rejects_unknown_options() {
    let project = Project::outside();
    let help = project.guide(&["--help"]);
    assert!(help.status.success());
    let text = String::from_utf8(help.stdout).unwrap();
    assert!(TASKS.iter().all(|task| text.contains(task)));
    for args in [&["--task", "unknown"][..], &["--apply"], &["--task"]] {
        let out = project.guide(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}

#[test]
fn broken_and_bare_repositories_do_not_suggest_git_init() {
    let bare = Project::outside();
    bare.git(&["init", "--bare", "-q", "--template="]);
    let broken = Project::outside();
    broken.write(".git", "gitdir: private-missing\n");
    for project in [bare, broken] {
        let out = project.guide(&["--task", "resume", "--json"]);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty() && !out.stderr.is_empty());
    }
}
