//! End to end, in a throwaway repository: init, named git hooks, the stage gate, agent hooks.

use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const SIMPLE: &str = "def total(items):\n    return sum(item.price for item in items)\n";

/// Deep nesting: cognitive complexity far above 15.
const TANGLED: &str = r#"def total(items, mode, flag, other):
    result = 0
    for item in items:
        if item.price > 0:
            if mode == "a":
                for sub in item.parts:
                    if sub and flag:
                        while sub.next:
                            if other or sub.x:
                                if sub.y and not sub.z:
                                    result += 1
                                elif sub.w:
                                    result -= 1
                                else:
                                    result *= 2
                            sub = sub.next
            elif mode == "b" and flag or other:
                try:
                    result += item.price
                except ValueError:
                    if flag:
                        result = 0
    return result
"#;

struct Repo {
    dir: tempfile::TempDir,
    data: tempfile::TempDir,
}

#[path = "support/ci_inputs.rs"]
mod ci_inputs;

#[path = "support/doctor_inventory.rs"]
mod doctor_inventory;

#[path = "support/kimun.rs"]
mod kimun;
use kimun::has_km;

impl Repo {
    fn new() -> Repo {
        Self::with_sources(&[])
    }

    fn with_sources(sources: &[(&str, &str)]) -> Repo {
        let repo = Repo {
            dir: tempfile::tempdir().unwrap(),
            data: tempfile::tempdir().unwrap(),
        };
        repo.git(&["init", "-q", "-b", "main"]);
        repo.write("app.py", SIMPLE);
        for (path, text) in sources {
            repo.write(path, text);
        }
        repo.git(&["add", "."]);
        repo.git(&["commit", "-qm", "feat: start"]);
        repo.git(&["checkout", "-q", "-b", "work"]);
        let init = repo.run(
            &["ariki", "init", "--agents", "claude,codex,agy,cursor"],
            None,
        );
        assert!(
            init.status.success(),
            "{}",
            String::from_utf8_lossy(&init.stderr)
        );
        repo.git(&["add", "."]);
        assert!(
            repo.git(&["commit", "-qm", "chore: wire ariki"])
                .status
                .success()
        );
        repo
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.dir.path().join(rel)
    }

    fn write(&self, rel: &str, text: &str) {
        std::fs::write(self.path(rel), text).unwrap();
    }

    fn run(&self, cmd: &[&str], stdin: Option<&str>) -> Output {
        let bin_dir = Path::new(env!("CARGO_BIN_EXE_ariki"))
            .parent()
            .unwrap()
            .to_path_buf();
        let path = format!(
            "{}:{}",
            bin_dir.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut child = Command::new(cmd[0])
            .args(&cmd[1..])
            .current_dir(self.dir.path())
            .envs([("HOME", self.data.path())])
            .env("PATH", path)
            .env("ARIKI_DATA_DIR", self.data.path())
            .envs([
                ("GIT_AUTHOR_NAME", "t"),
                ("GIT_AUTHOR_EMAIL", "t@example.com"),
            ])
            .envs([
                ("GIT_COMMITTER_NAME", "t"),
                ("GIT_COMMITTER_EMAIL", "t@example.com"),
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = stdin.unwrap_or("").to_string();
        let mut pipe = child.stdin.take().unwrap();
        std::thread::spawn(move || std::io::Write::write_all(&mut pipe, input.as_bytes()));
        child.wait_with_output().unwrap()
    }

    fn git(&self, args: &[&str]) -> Output {
        let mut cmd = vec!["git"];
        cmd.extend_from_slice(args);
        self.run(&cmd, None)
    }

    fn hook(&self, agent: &str, event: &str, payload: Value) -> String {
        let out = self.run(&["ariki", "hook", agent, event], Some(&payload.to_string()));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn json(&self, rel: &str) -> Value {
        serde_json::from_str(&std::fs::read_to_string(self.path(rel)).unwrap()).unwrap()
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn init_wires_every_agent_and_is_idempotent() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    assert!(repo.json(".claude/settings.json")["hooks"]["Stop"].is_array());
    assert_eq!(
        repo.json(".claude/settings.json")["attribution"],
        json!({"commit":"","pr":"","sessionUrl":false})
    );
    let guide = std::fs::read_to_string(repo.path("AGENTS.md")).unwrap();
    assert_eq!(guide.matches("<!-- ariki:attribution -->").count(), 1);
    let section = guide.rsplit("## ").next().unwrap();
    assert!(section.starts_with("Commit attribution\n\n- Omit"));
    assert!(repo.path(".codex/hooks.json").is_file());
    assert!(repo.json(".agents/hooks.json")["ariki-stop"].is_object());
    assert_eq!(repo.json(".cursor/hooks.json")["version"], 1);
    assert_eq!(
        repo.json(".cursor/hooks.json")["hooks"]["sessionStart"][0]["command"],
        "ariki hook cursor baseline"
    );
    assert_eq!(
        repo.json(".agents/hooks.json")["ariki-baseline"]["SessionStart"][0]["command"],
        "ariki hook agy baseline"
    );
    assert_eq!(
        std::fs::read_to_string(repo.path("CLAUDE.md"))
            .unwrap()
            .trim(),
        "@AGENTS.md"
    );
    assert!(
        repo.run(&["ariki", "init", "--agents", "claude"], None)
            .status
            .success()
    );
    assert_eq!(
        repo.json(".claude/settings.json")["hooks"]["Stop"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    // `git hook list` and named hooks need a recent Git. Older ones get hook files.
    let listed = repo.git(&["hook", "list", "pre-commit"]);
    let named = String::from_utf8_lossy(&listed.stdout).contains("ariki-stage");
    let classic = std::fs::read_to_string(repo.path(".git/hooks/pre-commit"))
        .is_ok_and(|hook| hook.contains("managed by ariki"));
    assert!(named || classic, "{listed:?}");
}

#[test]
fn commit_message_gate() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write("notes.md", "# notes\n");
    repo.git(&["add", "notes.md"]);
    let bad = repo.git(&["commit", "-qm", "changed stuff"]);
    assert!(!bad.status.success());
    assert!(stderr(&bad).contains("Conventional Commits"));
    assert!(
        repo.git(&["commit", "-qm", "docs: add notes"])
            .status
            .success()
    );
}

#[test]
fn stage_gate_only_sees_the_stage() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write("app.py", TANGLED);
    repo.write("README.md", "# app\n");
    repo.git(&["add", "README.md"]);
    let unrelated = repo.git(&["commit", "-qm", "docs: readme"]);
    assert!(
        unrelated.status.success(),
        "unstaged tangled code must not fail: {}",
        stderr(&unrelated)
    );
    repo.git(&["add", "app.py"]);
    let res = repo.git(&["commit", "-qm", "feat: tangled"]);
    assert!(!res.status.success());
    assert!(stderr(&res).contains("cognitive complexity"));
    assert!(stderr(&res).contains("total"));
}

#[test]
fn stop_hook_hands_problems_back_until_fixed() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    let payload = json!({"session_id": "s1", "cwd": repo.dir.path(), "stop_hook_active": false});
    repo.hook("claude", "session-start", payload.clone());
    repo.write("app.py", TANGLED);
    let out: Value = serde_json::from_str(&repo.hook("claude", "stop", payload.clone())).unwrap();
    assert_eq!(out["decision"], "block");
    assert!(
        out["reason"]
            .as_str()
            .unwrap()
            .contains("cognitive complexity")
    );
    repo.write("app.py", SIMPLE);
    assert_eq!(repo.hook("claude", "stop", payload), "");
}

#[test]
fn stop_hook_never_traps_the_agent() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    let payload = json!({"session_id": "s2", "cwd": repo.dir.path(), "stop_hook_active": true});
    repo.hook("claude", "session-start", payload.clone());
    repo.write("app.py", TANGLED);
    let answers: Vec<String> = (0..4)
        .map(|_| repo.hook("claude", "stop", payload.clone()))
        .collect();
    assert!(answers[..3].iter().all(|a| a.contains("block")));
    assert_eq!(answers[3], "", "after the budget the agent is let go");
}

#[test]
fn stop_rearms_after_reverting_to_the_dirty_baseline() {
    if !has_km() {
        return;
    }
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    assert!(repo.git(&["init", "-q"]).status.success());
    repo.write("generated.py", TANGLED);
    repo.write("app.py", "def total():\n    return 1\n");
    let payload = json!({"session_id":"revert","cwd":repo.dir.path()});
    repo.hook("codex", "baseline", payload.clone());
    let stop = || repo.hook("codex", "stop", payload.clone());
    repo.write("app.py", TANGLED);
    for _ in 0..3 {
        let reply = stop();
        assert!(reply.contains("app.py") && !reply.contains("generated.py"));
    }
    assert!(stop().is_empty());
    repo.write("app.py", "def total():\n    return 1\n");
    assert!(stop().is_empty());
    repo.write("app.py", &TANGLED.replace("total", "second"));
    assert!(stop().contains("app.py"));
}

#[test]
fn stop_resets_after_restoring_a_dirty_file_to_head() {
    check_clean_stop(false);
}

#[test]
fn stop_resets_after_an_independent_commit_cleans_the_tree() {
    check_clean_stop(true);
}

fn check_clean_stop(commit: bool) {
    if !has_km() {
        return;
    }
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    assert!(repo.git(&["init", "-q", "-b", "fixture"]).status.success());
    repo.write("app.py", SIMPLE);
    assert!(repo.git(&["add", "app.py"]).status.success());
    assert!(
        repo.git(&["commit", "-qm", "test: seed fixture"])
            .status
            .success()
    );
    repo.write("app.py", "def total():\n    return 1\n");
    let payload = json!({"session_id":"pending","cwd":repo.dir.path()});
    repo.hook("codex", "baseline", payload.clone());
    let stop = || repo.hook("codex", "stop", payload.clone());
    repo.write("app.py", TANGLED);
    for _ in 0..3 {
        assert!(stop().contains("app.py"));
    }
    assert!(stop().is_empty());
    if commit {
        assert!(
            repo.git(&["commit", "-qam", "test: independent update"])
                .status
                .success()
        );
    } else {
        repo.write("app.py", SIMPLE);
    }
    let status = repo.git(&["status", "--porcelain"]);
    assert!(status.status.success() && status.stdout.is_empty());
    assert!(stop().is_empty());
    let db = rusqlite::Connection::open(repo.data.path().join("ariki.db")).unwrap();
    let result: (String, String) = db
        .query_row(
            "SELECT decision, rule FROM events WHERE event='stop' ORDER BY rowid DESC LIMIT 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(result, ("skip".into(), "no pending session changes".into()));
    repo.write("next.py", TANGLED);
    let answer = stop();
    assert!(answer.contains("next.py") && !answer.contains("app.py"));
}

fn has_ast_grep() -> bool {
    Command::new("ast-grep")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn stop_hook_names_the_calls_a_change_left_behind_once() {
    if !has_km() || !has_ast_grep() {
        return;
    }
    let repo = Repo::new();
    repo.write("lib.py", "def parse(text):\n    return text\n");
    repo.write(
        "cli.py",
        "from lib import parse\n\n\ndef main():\n    return parse(\"x\")\n",
    );
    repo.git(&["add", "."]);
    repo.git(&["commit", "-qm", "feat: parse"]);
    let payload = json!({"session_id": "s4", "cwd": repo.dir.path(), "stop_hook_active": false});
    repo.hook("claude", "session-start", payload.clone());
    repo.write("lib.py", "def parse(text, strict):\n    return text\n");
    let out: Value = serde_json::from_str(&repo.hook("claude", "stop", payload.clone())).unwrap();
    assert_eq!(out["decision"], "block");
    let reason = out["reason"].as_str().unwrap();
    assert!(reason.contains("cli.py:5 in main"), "{reason}");
    assert_eq!(repo.hook("claude", "stop", payload), "", "named once");
}

#[test]
fn stop_gates_only_what_the_session_changed() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    // another session left tangled, uncommitted work behind
    repo.write("app.py", TANGLED);
    let payload = json!({"session_id": "s3", "cwd": repo.dir.path()});
    repo.hook("claude", "session-start", payload.clone());
    assert_eq!(
        repo.hook("claude", "stop", payload.clone()),
        "",
        "not this session's"
    );
    // plan mode never blocks, even on its own changes
    repo.write("other.py", TANGLED);
    let plan = json!({"session_id": "s3", "cwd": repo.dir.path(), "permission_mode": "plan"});
    assert_eq!(repo.hook("claude", "stop", plan), "");
    // outside plan mode the session's own file is gated
    let out: Value = serde_json::from_str(&repo.hook("claude", "stop", payload)).unwrap();
    assert_eq!(out["decision"], "block");
    let reason = out["reason"].as_str().unwrap();
    assert!(
        reason.contains("other.py") && !reason.contains("app.py"),
        "{reason}"
    );
}

#[test]
fn post_edit_and_pre_tool() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write("app.py", TANGLED);
    let edit = json!({"cwd": repo.dir.path(), "tool_name": "Write", "tool_input": {"file_path": repo.path("app.py")}});
    let out: Value = serde_json::from_str(&repo.hook("claude", "post-edit", edit)).unwrap();
    assert_eq!(out["decision"], "block");
    let bash = json!({"cwd": repo.dir.path(), "tool_name": "Bash", "tool_input": {"command": "git commit --no-verify -m x"}});
    let out: Value = serde_json::from_str(&repo.hook("claude", "pre-tool", bash)).unwrap();
    assert_eq!(out["hookSpecificOutput"]["permissionDecision"], "deny");
}

#[test]
fn statusline_and_stats() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    let payload = json!({"session_id": "s", "model": {"display_name": "Opus"},
        "workspace": {"current_dir": repo.dir.path()}, "context_window": {"used_percentage": 42},
        "cost": {"total_cost_usd": 1.5, "total_lines_added": 30}});
    let out = repo.run(&["ariki", "statusline"], Some(&payload.to_string()));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("ctx 42%") && text.contains("⎇ work"),
        "{text}"
    );
    let stats = repo.run(&["ariki", "stats", "--json"], None);
    let stats: Value = serde_json::from_slice(&stats.stdout).unwrap();
    assert!(stats["events"]["git:pre-commit"]["count"].as_u64() >= Some(1));
    assert_eq!(stats["sessions"][0]["cost_usd"], 1.5);
}

#[test]
fn main_is_never_committed_to() {
    let repo = Repo::new();
    repo.git(&["checkout", "-q", "main"]);
    repo.git(&["merge", "-q", "--ff-only", "work"]);
    repo.write("b.py", "x = 1\n");
    repo.git(&["add", "b.py"]);
    let out = repo.git(&["commit", "-qm", "feat: b"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ariki wt new"));
    repo.git(&["checkout", "-q", "-b", "feat/b"]);
    assert!(repo.git(&["commit", "-qm", "feat: b"]).status.success());
}

#[test]
fn telemetry_keeps_decisions_without_commands_or_commit_messages() {
    let repo = Repo::new();
    let marker = "private-synthetic-marker";
    let payload = json!({"cwd": repo.dir.path(), "tool_name": "Bash", "tool_input": {"command": format!("git push --force origin {marker}")}});
    let out = repo.hook("codex", "pre-tool", payload);
    assert!(out.contains("deny"), "{out}");
    repo.write("message.txt", marker);
    let msg = repo.run(&["ariki", "git", "commit-msg", "message.txt"], None);
    assert!(!msg.status.success());
    assert!(stderr(&msg).contains(marker));
    let db = rusqlite::Connection::open(repo.data.path().join("ariki.db")).unwrap();
    let edit = json!({"cwd": repo.dir.path(), "tool_name": "Write", "tool_input": {"file_path": repo.path("message.txt")}});
    repo.hook("claude", "post-edit", edit);
    let rule: String = db
        .query_row(
            "SELECT rule FROM events WHERE event='post-edit' ORDER BY rowid DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(!rule.contains("message.txt"));
    for (agent, decision) in [("codex", "deny"), ("git", "fail")] {
        let detail: String = db.query_row("SELECT detail FROM events WHERE agent=?1 AND decision=?2 ORDER BY rowid DESC LIMIT 1",[agent,decision], |r|r.get(0)).unwrap();
        assert!(detail.is_empty());
    }
}

#[test]
fn git_gates_record_how_long_they_took() {
    let repo = Repo::new();
    repo.write("message.txt", "not conventional");
    let blocked = repo.run(&["ariki", "git", "commit-msg", "message.txt"], None);
    assert!(!blocked.status.success());
    repo.run(&["ariki", "git", "pre-commit"], None);
    repo.run(&["ariki", "git", "pre-push"], None);
    let db = rusqlite::Connection::open(repo.data.path().join("ariki.db")).unwrap();
    for event in ["commit-msg", "pre-commit", "pre-push"] {
        let (runs, untimed): (i64, i64) = db
            .query_row(
                "SELECT count(*), sum(duration_ms <= 0) FROM events WHERE agent='git' AND event=?1",
                [event],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert!(runs > 0, "{event} was not recorded");
        assert_eq!(untimed, 0, "{event} has runs without a duration");
    }
}

#[test]
fn first_turn_reports_only_the_new_change() {
    if !has_km() {
        return;
    }
    for (agent, key, field) in [
        ("cursor", "conversation_id", "followup_message"),
        ("agy", "conversationId", "reason"),
    ] {
        let repo = Repo::new();
        repo.write("previous.py", TANGLED);
        let payload = json!({"cwd":repo.dir.path(),(key):"first"});
        let start_key = if agent == "cursor" { "session_id" } else { key };
        let start = json!({"cwd":repo.dir.path(),(start_key):"first"});
        assert_eq!(repo.hook(agent, "baseline", start), "");
        repo.write("app.py", TANGLED);
        let result = repo.hook(agent, "stop", payload.clone());
        let out: Value = serde_json::from_str(&result).unwrap();
        let feedback = out[field].as_str().unwrap();
        assert!(
            feedback.contains("app.py") && !feedback.contains("previous.py"),
            "{feedback}"
        );
        repo.write("app.py", SIMPLE);
        assert_eq!(repo.hook(agent, "stop", payload), "");
    }
}

#[test]
fn stale_docs_reach_stop_and_the_actual_git_hook() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    let guide = "---\ncovers:\n  - app.py\n---\nInitial behavior\n";
    repo.write("guide.md", guide);
    repo.write(".ariki.toml", "[gate]\nstale_docs=true\n");
    repo.git(&["add", "guide.md", ".ariki.toml"]);
    let setup = repo.git(&["commit", "-qm", "docs: cover app"]);
    assert!(setup.status.success(), "{setup:?}");
    let payload = json!({"cwd":repo.dir.path(),"session_id":"drift"});
    repo.hook("codex", "session-start", payload.clone());
    repo.write("app.py", "def total():\n    return 42\n");
    let feedback = repo.hook("codex", "stop", payload.clone());
    assert!(
        feedback.contains("guide.md") && feedback.contains("app.py"),
        "{feedback}"
    );
    repo.git(&["add", "app.py"]);
    let blocked = repo.git(&["commit", "-qm", "feat: return total"]);
    assert!(
        !blocked.status.success() && String::from_utf8_lossy(&blocked.stderr).contains("guide.md"),
        "{blocked:?}"
    );
    repo.write("guide.md", &format!("{guide}The total is 42.\n"));
    assert_eq!(repo.hook("codex", "stop", payload), "");
    let partial = repo.run(&["ariki", "check", "--stage"], None);
    assert!(
        !partial.status.success()
            && String::from_utf8_lossy(&partial.stdout).contains("unstaged Markdown"),
        "{partial:?}"
    );
    repo.git(&["add", "guide.md"]);
    let fixed = repo.git(&["commit", "-qm", "feat: document total"]);
    assert!(fixed.status.success(), "{fixed:?}");
}

#[test]
fn stale_docs_at_ci_use_the_committed_range() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write("guide.md", "Read [app](app.py) for the behavior.\n");
    repo.git(&["add", "guide.md"]);
    assert!(
        repo.git(&["commit", "-qm", "docs: reference app"])
            .status
            .success()
    );
    repo.write("app.py", "def total():\n    return 1\n");
    repo.git(&["add", "app.py"]);
    assert!(
        repo.git(&["commit", "-qm", "feat: return one"])
            .status
            .success()
    );
    repo.write(".ariki.toml", "[gate]\nstale_docs=true\n");
    repo.git(&["add", ".ariki.toml"]);
    assert!(
        repo.git(&["commit", "-qm", "chore: adopt docs gate"])
            .status
            .success()
    );
    let result = repo.run(&["ariki", "ci", "--base", "HEAD~2"], None);
    assert!(
        !result.status.success() && String::from_utf8_lossy(&result.stdout).contains("guide.md"),
        "{result:?}"
    );
    repo.write(
        "guide.md",
        "Read [app](app.py) for total, which returns one.\n",
    );
    repo.git(&["add", "guide.md"]);
    assert!(
        repo.git(&["commit", "-qm", "docs: explain total"])
            .status
            .success()
    );
    let fixed = repo.run(&["ariki", "ci", "--base", "HEAD~3"], None);
    assert!(fixed.status.success(), "{fixed:?}");
}

#[test]
fn staged_docs_do_not_trust_worktree_settings_or_unreadable_patches() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write(".ariki.toml", "[gate]\nstale_docs=true\n");
    repo.write("guide.md", "---\ncovers:\n  - app.py\n---\nBehavior\n");
    repo.git(&["add", "guide.md", ".ariki.toml"]);
    assert!(
        repo.git(&["commit", "-qm", "docs: enable drift checks"])
            .status
            .success()
    );
    repo.write(".ariki.toml", "[gate]\nstale_docs=false\n");
    repo.write("app.py", "def total():\n    return 42\n");
    repo.git(&["add", "app.py"]);
    let check = |msg: &str| {
        let result = repo.run(&["env", "GIT_TRACE=1", "ariki", "check", "--stage"], None);
        assert!(
            !result.status.success() && String::from_utf8_lossy(&result.stdout).contains(msg),
            "{result:?}"
        );
    };
    check("guide.md");
    std::fs::write(repo.path("mixed.txt"), [0xff, 10]).unwrap();
    repo.git(&["add", "mixed.txt"]);
    check("UTF-8");
    std::fs::rename(repo.path(".kimun.toml"), repo.path("backup.toml")).unwrap();
    repo.git(&["add", "-u", ".kimun.toml"]);
    repo.write(".kimun.toml", "[docs]\nignore=['guide.md']\n");
    check("untracked .kimun.toml");
    std::fs::write(repo.path(".ariki.toml"), [0xff, 10]).unwrap();
    repo.git(&["add", ".ariki.toml"]);
    repo.write(".ariki.toml", "[gate]\nstale_docs=false\n");
    check("Invalid staged .ariki.toml");
}

#[test]
fn agent_setup_keeps_the_existing_git_manager() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    repo.git(&["init", "-q", "-b", "work"]);
    repo.git(&["config", "--local", "core.hooksPath", "custom-hooks"]);
    let before = std::fs::read(repo.path(".git/config")).unwrap();
    repo.write(".kimun.toml", "# local calibration\n");
    let out = repo.run(
        &["ariki", "init", "--no-git-hooks", "--agents", "codex"],
        None,
    );
    assert!(out.status.success(), "{out:?}");
    assert!(repo.path(".codex/hooks.json").exists());
    assert_eq!(std::fs::read(repo.path(".git/config")).unwrap(), before);
    assert_eq!(
        std::fs::read_to_string(repo.path(".kimun.toml")).unwrap(),
        "# local calibration\n"
    );
}

#[test]
fn doctor_distinguishes_registration_from_local_dispatches() {
    let repo = Repo::new();
    let check = || repo.run(&["ariki", "doctor", "--hooks"], None);
    let first = check();
    let text = String::from_utf8_lossy(&first.stdout);
    assert!(first.status.success(), "{text}");
    assert_eq!(text.matches("simulated pre-tool passed").count(), 4);
    assert_eq!(text.matches("registered · not observed").count(), 16);
    assert_eq!(text.matches("Command safety · pre-tool:").count(), 4);
    assert_eq!(text.matches("Session checks · session-start:").count(), 2);
    assert_eq!(text.matches("Session baseline · baseline:").count(), 2);
    assert_eq!(text.matches("Edit checks · post-edit:").count(), 4);
    assert_eq!(text.matches("Final quality checks · stop:").count(), 4);
    assert!(text.contains("Client discovery and trust unknown"));
    repo.hook(
        "claude",
        "pre-tool",
        json!({"tool_name":"Bash","tool_input":{"command":"git push -f"}}),
    );
    repo.run(&["ariki", "hook", "codex", "pre-tool"], Some("broken"));
    let out = check();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("1 calls, 0 invalid inputs"), "{text}");
    assert!(text.contains("1 calls, 1 invalid inputs"), "{text}");
    assert!(!text.contains("push -f"));
    let badge = || {
        let out = repo.run(&["ariki", "statusline"], Some("{}"));
        String::from_utf8_lossy(&out.stdout).contains("ariki doctor --hooks")
    };
    assert!(!badge());
    repo.run(&["ariki", "hook", "codex", "pre-tool"], Some("[]"));
    assert!(badge());
    repo.write(".ariki.toml", "[telemetry]\nenabled=false\n");
    let out = check();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!badge());
    assert!(text.contains("Telemetry disabled") && !text.contains("invalid inputs"));
}

#[test]
fn doctor_repairs_only_exact_project_duplicates_with_consent() {
    let repo = Repo::new();
    let path = ".codex/hooks.json";
    let mut settings = repo.json(path);
    let groups = settings["hooks"]["Stop"].as_array_mut().unwrap();
    groups.push(groups[0].clone());
    groups.push(json!({"hooks":[{"command":"touch never-run"}]}));
    let bytes = settings.to_string();
    repo.write(path, &bytes);
    let repair = |answer| repo.run(&["ariki", "doctor", "--hooks", "--fix"], Some(answer));
    assert!(!repair("no\n").status.success());
    assert_eq!(repo.json(path), settings);
    assert!(repair("yes\n").status.success());
    assert_eq!(
        std::fs::read_to_string(repo.path(".codex/hooks.json.ariki.bak")).unwrap(),
        bytes
    );
    settings["hooks"]["Stop"].as_array_mut().unwrap().remove(0);
    assert_eq!(repo.json(path), settings);
    assert!(!repo.path("never-run").exists());
    repo.write(path, &bytes);
    assert!(!repair("yes\n").status.success());
    assert_eq!(std::fs::read_to_string(repo.path(path)).unwrap(), bytes);
}

#[test]
fn doctor_checks_command_locations_and_retired_user_paths_without_echoing_commands() {
    let repo = Repo::new();
    let path = ".cursor/hooks.json";
    let mut data = repo.json(path);
    data["hooks"]["stop"][0] = json!({"command":"echo ignored","note":"ariki hook cursor stop"});
    repo.write(path, &data.to_string());
    let home = repo.data.path();
    std::fs::create_dir_all(home.join(".codex")).unwrap();
    let user = home.join(".codex/hooks.json");
    let old = home.join("private-name");
    let cmd = format!("'{}'", old.display());
    let profile = json!({"hooks":{"Stop":[{"hooks":[{"command":cmd}]}]}}).to_string();
    std::fs::write(&user, &profile).unwrap();
    let out = repo.run(
        &[
            "ariki",
            "doctor",
            "--hooks",
            "--retired-hook",
            old.to_str().unwrap(),
        ],
        None,
    );
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("stop: missing") && text.contains("retired user hook"),
        "{text}"
    );
    assert!(!text.contains("private-name"));
    assert_eq!(std::fs::read_to_string(user).unwrap(), profile);
    repo.write(path, "{");
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(String::from_utf8_lossy(&out.stdout).contains("invalid JSON"));
    assert!(!repo.path(".cursor/hooks.json.ariki.bak").exists());
}

#[test]
fn doctor_limits_plugin_checks_to_enabled_user_installs() {
    let repo = Repo::new();
    let home = repo.data.path().canonicalize().unwrap();
    let root = home.join(".claude/plugins/cache/example");
    std::fs::create_dir_all(root.join(".claude-plugin")).unwrap();
    let manifest = root.join(".claude-plugin/plugin.json");
    let config = home.join(".claude/settings.json");
    let registry = json!({"plugins":{"example":[{"scope":"user","installPath":root}]}});
    std::fs::write(
        home.join(".claude/plugins/installed_plugins.json"),
        registry.to_string(),
    )
    .unwrap();
    let write = |command: &str| {
        let data = json!({"hooks":{"SessionStart":[{"hooks":[{"command":command}]}]}});
        std::fs::write(&manifest, data.to_string()).unwrap();
    };
    let check = |enabled: bool| {
        std::fs::write(
            &config,
            json!({"enabledPlugins":{"example":enabled}}).to_string(),
        )
        .unwrap();
        repo.run(&["ariki", "doctor", "--hooks"], None)
    };
    write("bash '${CLAUDE_PLUGIN_ROOT}/script.sh'");
    assert!(check(false).status.success());
    let bad = check(true);
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stdout).contains("CLAUDE_PLUGIN_ROOT"));
    write(r#"bash "${CLAUDE_PLUGIN_ROOT}/script.sh""#);
    assert!(check(true).status.success());
}

#[test]
fn doctor_reports_user_routes_overlap_and_unattributed_calls() {
    let repo = Repo::new();
    let path = ".codex/hooks.json";
    let home = repo.data.path();
    let file = home.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::copy(repo.path(path), &file).unwrap();
    let report = || {
        let out = repo.run(&["ariki", "doctor", "--hooks"], None);
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    assert!(report().1.contains("stop: possible overlap"));
    std::fs::remove_file(repo.path(path)).unwrap();
    let (ok, text) = report();
    assert!(ok && text.contains("stop: user registered"), "{text}");
    repo.hook(
        "codex",
        "pre-tool",
        json!({"tool_name":"Bash","tool_input":{"command":"git push -f"}}),
    );
    std::fs::remove_file(&file).unwrap();
    let (ok, text) = report();
    assert!(
        ok && text.contains("pre-tool: observed without a direct registration"),
        "{text}"
    );
    assert!(text.contains("1 policy blocks"), "{text}");
    let missing = format!("{}/private-tool/ariki hook codex stop", home.display());
    let profile = json!({"hooks":{"Stop":[{"hooks":[{"type":"command","command":missing}]}]}});
    std::fs::write(file, profile.to_string()).unwrap();
    let (ok, text) = report();
    assert!(
        !ok && text.contains("absolute hook paths missing"),
        "{text}"
    );
    assert!(text.contains("stop: user custom settings"), "{text}");
    assert!(!text.contains("private-tool"));
}

#[test]
fn doctor_reads_linked_settings_but_never_repairs_them() {
    let repo = Repo::new();
    let name = ".codex/hooks.json";
    let profile = repo.path(name);
    let target = repo.data.path().join("linked.json");
    let mut data = repo.json(name);
    std::fs::rename(&profile, &target).unwrap();
    std::os::unix::fs::symlink(&target, &profile).unwrap();
    data["hooks"]["Stop"][0]["hooks"][0]["timeout"] = json!(25);
    std::fs::write(&target, data.to_string()).unwrap();
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("custom settings"));
    let list = data["hooks"]["PreToolUse"].as_array_mut().unwrap();
    list.push(list[0].clone());
    std::fs::write(&target, data.to_string()).unwrap();
    let out = repo.run(&["ariki", "doctor", "--hooks", "--fix"], Some("yes\n"));
    assert!(!out.status.success());
    assert!(profile.is_symlink());
    assert_eq!(repo.json(name), data);
}

#[test]
fn client_snippets_are_read_only_and_codex_stays_native() {
    let repo = Repo::new();
    for client in ["claude", "cursor", "agy"] {
        let out = repo.run(&["ariki", "statusline", "--config", client], None);
        assert!(out.status.success(), "{}", stderr(&out));
        let config: Value = serde_json::from_slice(&out.stdout).unwrap();
        let status = &config["statusLine"];
        assert_eq!(status["type"], "command");
        assert!(
            status["command"]
                .as_str()
                .unwrap()
                .ends_with(&format!(" statusline --agent {client}"))
        );
        match client {
            "cursor" => assert_eq!(status["updateIntervalMs"], 5000),
            "agy" => assert_eq!(status["stack_with_default"], true),
            _ => assert_eq!(status["padding"], 0),
        }
    }
    let native = repo.run(&["ariki", "statusline", "--config", "codex"], None);
    let config: toml::Value = toml::from_str(std::str::from_utf8(&native.stdout).unwrap()).unwrap();
    let items = config["tui"]["status_line"].as_array().unwrap();
    assert!(items.iter().any(|item| item.as_str() == Some("git-branch")));
    assert!(
        !repo
            .run(
                &["ariki", "statusline", "--install", "--config", "cursor"],
                None
            )
            .status
            .success()
    );
    assert!(!repo.data.path().join(".claude/settings.json").exists());
}

#[test]
fn statusline_keeps_clients_separate() {
    let repo = Repo::new();
    for client in ["cursor", "agy"] {
        let payload = json!({"session_id":"shared","model":{"display_name":"test"},"context_window":{"used_percentage":32}});
        let result = repo.run(
            &["ariki", "statusline", "--agent", client],
            Some(&payload.to_string()),
        );
        assert!(result.status.success());
        let text = String::from_utf8_lossy(&result.stdout);
        assert!(text.contains("ctx 32%") && text.contains("work"), "{text}");
    }
    let db = rusqlite::Connection::open(repo.data.path().join("ariki.db")).unwrap();
    let count: i64 = db
        .query_row(
            "SELECT count(*) FROM sessions WHERE session=agent || ':shared' AND agent IN ('cursor','agy')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 2);
}

#[test]
fn statusline_respects_disabled_telemetry() {
    let repo = Repo::new();
    repo.write(".ariki.toml", "[telemetry]\nenabled=false\n");
    let out = repo.run(
        &["ariki", "statusline", "--agent", "cursor"],
        Some(r#"{"session_id":"disabled"}"#),
    );
    assert!(out.status.success());
    let db = rusqlite::Connection::open(repo.data.path().join("ariki.db")).unwrap();
    let count: i64 = db
        .query_row("SELECT count(*) FROM sessions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn missing_ci_tools_cannot_earn_a_pass_or_signoff() {
    let repo = Repo::new();
    let bin = git_only(&repo);
    let path = format!("PATH={}", bin.display());
    let run = |options: &[&str]| {
        let mut command = vec![
            "env",
            path.as_str(),
            env!("CARGO_BIN_EXE_ariki"),
            "ci",
            "--base",
            "HEAD",
        ];
        command.extend_from_slice(options);
        repo.run(&command, None)
    };
    let status = ".git/ariki/status.json";
    repo.write(status, r#"{"ci":{"ok":true},"change":{"ok":false}}"#);
    let out = run(&["--fresh"]);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{text} {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("incomplete") && text.contains("unavailable (km"),
        "{text}"
    );
    assert!(text.contains("unavailable (gitleaks"), "{text}");
    assert!(!text.contains("✓ health"));
    assert_eq!(repo.json(status), json!({"change":{"ok":false}}));
    let strict = run(&["--strict"]);
    assert_eq!(strict.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&strict.stdout).contains("incomplete"));
    let out = run(&["--json"]);
    assert!(out.status.success());
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["status"], "incomplete");
    assert_eq!(value["steps"][0]["status"], "unavailable");
    assert_eq!(value["steps"][1]["tool"], "gitleaks");
    for flags in [&["--signoff"][..], &["--strict", "--json", "--signoff"]] {
        let signed = run(flags);
        assert_eq!(signed.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&signed.stderr).contains("cannot sign off incomplete CI"));
        if flags.contains(&"--json") {
            let report: Value = serde_json::from_slice(&signed.stdout).unwrap();
            assert_eq!(report["status"], "incomplete");
        }
    }
}

#[test]
fn hook_review_never_runs_or_prints_git_commands() {
    let repo = Repo::new();
    repo.git(&["config", "hook.fixture.event", "post-checkout"]);
    repo.git(&[
        "config",
        "hook.fixture.command",
        "echo curl private-fixture",
    ]);
    let before = std::fs::read(repo.path(".git/config")).unwrap();
    let result = repo.run(&["ariki", "doctor", "--hooks"], None);
    let report = String::from_utf8_lossy(&result.stdout);
    assert!(
        !result.status.success() && report.contains("download tool"),
        "{report}"
    );
    assert!(!report.contains("private-fixture"));
    for args in [
        vec!["ariki", "init"],
        vec!["ariki", "doctor", "--hooks", "--fix"],
    ] {
        assert!(!repo.run(&args, Some("yes\n")).status.success());
    }
    assert_eq!(std::fs::read(repo.path(".git/config")).unwrap(), before);
}

#[test]
fn hook_review_covers_post_checkout_and_preserves_external_hooks() {
    use std::os::unix::fs::PermissionsExt;
    let repo = Repo::new();
    let name = ".githooks/post-checkout";
    std::fs::create_dir(repo.path(".githooks")).unwrap();
    repo.git(&["config", "core.hooksPath", ".githooks"]);
    let script = "#!/bin/sh\ntouch unexpected-execution\n# wget private-fixture\n";
    repo.write(name, script);
    let check = || repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(check().status.success(), "inactive file");
    std::fs::set_permissions(repo.path(name), std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = check();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        !out.status.success() && text.contains("Git post-checkout"),
        "{text}"
    );
    assert!(!text.contains("private-fixture"));
    assert!(!repo.run(&["ariki", "init"], None).status.success());
    assert!(!repo.path("unexpected-execution").exists());
    assert_eq!(std::fs::read_to_string(repo.path(name)).unwrap(), script);
    repo.write(name, "#!/bin/sh\nexit 0\n");
    assert!(check().status.success());
}

#[test]
fn hook_review_reports_a_conflict_without_replacing_it() {
    let repo = Repo::new();
    repo.git(&["config", "hook.ariki-stage.command", "echo custom"]);
    let before = std::fs::read(repo.path(".git/config")).unwrap();
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("modified, duplicate"));
    assert!(!repo.run(&["ariki", "init"], None).status.success());
    assert_eq!(std::fs::read(repo.path(".git/config")).unwrap(), before);
}

#[test]
fn hook_review_refuses_linked_and_oversized_hooks() {
    use std::os::unix::fs::symlink;
    let repo = Repo::new();
    let external = repo.data.path().join("outside");
    std::fs::write(&external, "private-fixture").unwrap();
    let dir = repo.path("review-hooks");
    std::fs::create_dir(&dir).unwrap();
    repo.git(&["config", "core.hooksPath", "review-hooks"]);
    let hook = dir.join("pre-commit");
    let check = || {
        let out = repo.run(&["ariki", "doctor", "--hooks"], None);
        assert!(!out.status.success());
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(
            text.contains("cannot safely inspect Git pre-commit"),
            "{text}"
        );
        assert!(!text.contains("private-fixture"));
    };
    symlink(&external, &hook).unwrap();
    check();
    std::fs::remove_file(&hook).unwrap();
    std::fs::hard_link(&external, &hook).unwrap();
    check();
    std::fs::remove_file(&hook).unwrap();
    std::fs::File::create(&hook)
        .unwrap()
        .set_len(256 * 1024 + 1)
        .unwrap();
    check();
    assert_eq!(
        std::fs::read_to_string(external).unwrap(),
        "private-fixture"
    );
}

#[test]
fn review_precedes_session_tasks_and_never_echoes_repo_instructions() {
    let repo = Repo::new();
    let payload = json!({"cwd":repo.dir.path(),"session_id":"review","conversationId":"review","conversation_id":"review"});
    let baseline = repo.path(".git/ariki/sessions/review.json");
    repo.git(&[
        "config",
        "hook.fixture.command",
        "echo curl private-fixture",
    ]);
    for (agent, kind) in [
        ("claude", "session-start"),
        ("codex", "session-start"),
        ("cursor", "baseline"),
        ("agy", "baseline"),
    ] {
        let out = repo.run(&["ariki", "hook", agent, kind], Some(&payload.to_string()));
        assert!(out.status.success());
        assert!(stderr(&out).contains("doctor --hooks"));
        let message = String::from_utf8_lossy(&out.stdout);
        assert!(!message.contains("private-fixture") && !stderr(&out).contains("private-fixture"));
        if kind == "session-start" {
            assert!(message.contains("doctor --hooks"));
        } else {
            assert!(message.is_empty());
        }
        assert!(!baseline.exists());
    }
    assert!(
        repo.hook("codex", "stop", payload.clone())
            .contains("doctor --hooks")
    );
    assert!(!baseline.exists());
    assert!(!repo.path(".git/ariki/stop-attempts.json").exists());
    repo.git(&["config", "hook.fixture.command", "echo reviewed"]);
    let clean = repo.hook("codex", "session-start", payload);
    assert!(!clean.contains("paused automatic"));
    assert!(baseline.is_file());
}

#[test]
fn review_covers_local_git_commands_before_session_work() {
    let repo = Repo::new();
    for key in [
        "core.fsmonitor",
        "filter.fixture.process",
        "diff.fixture.textconv",
        "core.sshCommand",
        "merge.fixture.driver",
        "gpg.program",
        "gpg.ssh.program",
        "credential.helper",
        "credential.https://example.invalid.helper",
    ] {
        repo.git(&["config", key, "echo private-fixture"]);
        let result = repo.run(&["ariki", "doctor", "--hooks"], None);
        let report = String::from_utf8_lossy(&result.stdout);
        assert!(
            report.contains("external commands") && !report.contains("private-fixture"),
            "{report}"
        );
        assert!(!result.status.success());
        let message = repo.hook(
            "claude",
            "session-start",
            json!({"cwd":repo.dir.path(),"session_id":"local"}),
        );
        assert!(message.contains("doctor --hooks"));
        assert!(!repo.path(".git/ariki/sessions/local.json").exists());
        repo.git(&["config", "--unset", key]);
    }
    repo.git(&[
        "config",
        "--global",
        "filter.fixture.process",
        "echo global-fixture",
    ]);
    repo.git(&["config", "core.fsmonitor", "false"]);
    let result = repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(!String::from_utf8_lossy(&result.stdout).contains("external commands"));
}

#[test]
fn review_rejects_an_intermediate_link_even_when_the_target_is_missing() {
    let repo = Repo::new();
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), repo.path("shared")).unwrap();
    repo.git(&["config", "core.hooksPath", "shared/missing/hooks"]);
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("linked or inaccessible"));
    assert!(!repo.run(&["ariki", "init"], None).status.success());
    assert!(!outside.path().join("missing").exists());
}

#[test]
fn approvals_are_interactive_checkout_specific_and_revocable() {
    let repo = Repo::new();
    let out = repo.run(
        &["python3", "-c", include_str!("command_approval.py")],
        None,
    );
    assert!(out.status.success(), "{}", stderr(&out));
}

#[test]
fn a_push_without_a_test_command_says_so_without_failing() {
    let repo = Repo::new();
    let seen = |config: &str, command: &[&str]| {
        repo.write(".ariki.toml", config);
        let out = repo.run(command, None);
        String::from_utf8_lossy(&out.stdout).into_owned()
    };
    let push = ["ariki", "push-check", "--base", "HEAD"];
    let doctor = ["ariki", "doctor"];
    let missing = seen("[checks]\ntest = \"\"\n", &push);
    assert!(missing.contains("· no tests ran: `test`"), "{missing}");
    assert!(!missing.contains("✗ no tests"), "{missing}");
    let warned = seen("[checks]\ntest = \"\"\n", &doctor);
    assert!(warned.contains("⚠ no tests before push"), "{warned}");
    let ran = "[checks]\ntest = \"true private-argument\"\n";
    assert!(!seen(ran, &push).contains("no tests ran"));
    let quiet = seen(ran, &doctor);
    assert!(quiet.contains("✓ tests before push"), "{quiet}");
    assert!(!quiet.contains("private-argument"), "{quiet}");
    let broken = seen("[checks\n", &doctor);
    assert!(broken.contains("tests before push: unknown"), "{broken}");
}

#[test]
fn blank_project_commands_never_count_as_completed_checks() {
    let repo = Repo::new();
    repo.write(".ariki.toml", "[checks]\nlint = '  '\ntest = '  '\n");
    assert!(repo.git(&["add", ".ariki.toml"]).status.success());
    let commit = repo.git(&["commit", "-qm", "test: blank commands"]);
    assert!(commit.status.success(), "{commit:?}");
    let push = repo.run(&["ariki", "push-check", "--base", "HEAD"], None);
    assert!(String::from_utf8_lossy(&push.stdout).contains("no tests ran"));
    let doctor = repo.run(&["ariki", "doctor"], None);
    assert!(String::from_utf8_lossy(&doctor.stdout).contains("no tests before push"));
    let ci = repo.run(
        &["ariki", "ci", "--base", "HEAD", "--strict", "--json"],
        None,
    );
    let report: Value = serde_json::from_slice(&ci.stdout).unwrap();
    for name in ["lint", "test"] {
        let skipped = report["skipped"].as_array().unwrap();
        assert!(
            skipped.contains(&json!({"name": name, "reason": "not_configured"})),
            "{report}"
        );
        assert!(
            !report["steps"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["name"] == name)
        );
    }
}

#[test]
fn blank_extra_step_fails_at_its_original_position() {
    let repo = Repo::new();
    repo.write(".ariki.toml", "[ci]\nsteps = ['true', '  ']\n");
    assert!(repo.git(&["add", ".ariki.toml"]).status.success());
    let commit = repo.git(&["commit", "-qm", "test: blank extra step"]);
    assert!(commit.status.success(), "{commit:?}");
    let ci = repo.run(&["ariki", "ci", "--base", "HEAD", "--json"], None);
    assert_eq!(ci.status.code(), Some(1), "{ci:?}");
    let report: Value = serde_json::from_slice(&ci.stdout).unwrap();
    assert_eq!(report["status"], "failed");
    let last = report["steps"].as_array().unwrap().last().unwrap();
    assert_eq!(last["name"], "ci.steps[1]");
    assert_eq!(last["status"], "failed");
    assert_eq!(last["cached"], false);
    let text = repo.run(&["ariki", "ci", "--base", "HEAD"], None);
    assert_eq!(text.status.code(), Some(1));
    let message = String::from_utf8_lossy(&text.stdout);
    assert!(
        message.contains("[ci.steps[1]]") && message.contains("Blank command"),
        "{message}"
    );
}

#[test]
fn progressive_duplication_checks_the_push_and_ci_range() {
    if !has_km() {
        return;
    }
    let block = "def process(items):\n    total = 0\n    for item in items:\n        amount = item.price * item.quantity\n        tax = amount * item.rate\n        fee = item.shipping\n        total += amount + tax + fee\n    return total\n";
    // Let km init calibrate the project with inherited debt. Both later
    // regressions stay within that independent budget.
    let repo = Repo::with_sources(&[("a.py", block), ("b.py", block), ("old.py", block)]);
    let commit = |message: &str| {
        repo.git(&["add", "."]);
        let result = repo.git(&["commit", "-qm", message]);
        assert!(result.status.success(), "{result:?}");
    };
    std::fs::remove_file(repo.path("old.py")).unwrap();
    commit("feat: baseline");
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    commit("chore: compare against baseline");
    let same = repo.run(&["ariki", "ci", "--base", "HEAD"], None);
    assert!(
        !same.status.success() && format!("{same:?}").contains("distinct base"),
        "{same:?}"
    );
    let ci = || repo.run(&["ariki", "ci", "--base", "HEAD~1"], None);
    let equal = ci();
    assert!(equal.status.success(), "{equal:?}");
    let detail = repo.run(
        &[
            "ariki",
            "ci",
            "--base",
            "HEAD~1",
            "--json",
            "--health-details",
        ],
        None,
    );
    let value: Value = serde_json::from_slice(&detail.stdout).unwrap();
    let checks = value["health_checks"].as_array().unwrap();
    assert!(
        checks
            .iter()
            .any(|row| row["check"] == "comparison_base" && row["status"] == "passed")
    );
    assert!(
        checks
            .iter()
            .any(|r| r["check"] == "progressive_duplication" && r["status"] == "passed")
    );
    assert!(
        !checks
            .iter()
            .any(|r| r["check"] == "dups" || r["provider"] == "rubocop")
    );
    assert!(
        repo.hook("claude", "stop", json!({"cwd": repo.dir.path()}))
            .is_empty()
    );
    let push = repo.run(&["ariki", "git", "pre-push"], None);
    assert!(push.status.success(), "{push:?}");
    std::fs::remove_file(repo.path("app.py")).unwrap();
    commit("refactor: delete unique code");
    let rising = ci();
    assert!(
        !rising.status.success() && format!("{rising:?}").contains("--fail-on-increase"),
        "{rising:?}"
    );
    repo.write("app.py", SIMPLE);
    repo.write(" copy.py", block);
    repo.write(
        ".ariki.toml",
        "[gate]\nprogressive_duplication = true\nmax_dup_ratio = 100.0\n",
    );
    commit("feat: add duplicate below ceiling");
    let copied = ci();
    assert!(
        !copied.status.success() && format!("{copied:?}").contains("Added lines overlap"),
        "{copied:?}"
    );
}

#[test]
fn progressive_duplication_respects_an_independent_kimun_limit() {
    if !has_km() {
        return;
    }
    let repo = Repo::new();
    repo.write(".kimun.toml", "[dups]\nmax_dup_ratio = 2.0\n");
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    let block = "def read_rows(rows):\n    result = []\n    for row in rows:\n        name = row.name\n        value = row.value\n        unit = row.unit\n        result.append((name, value, unit))\n    return result\n";
    repo.write("one.py", block);
    repo.write("two.py", block);
    let out = repo.run(&["ariki", "git", "pre-push"], None);
    assert!(
        !out.status.success() && format!("{out:?}").contains("Check .kimun.toml"),
        "{out:?}"
    );
}

#[path = "support/duplication.rs"]
mod duplication;

#[path = "support/git_path.rs"]
mod git_path;

fn git_only(repo: &Repo) -> PathBuf {
    let bin = repo.data.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    git_path::link(&bin);
    bin
}

// A committed change, a configured scanner and stand-ins for it and km.
fn scanner_repo() -> (Repo, PathBuf) {
    use std::os::unix::fs::symlink;
    let repo = Repo::new();
    repo.write(
        ".ariki.toml",
        "[checks]\nsecrets = false\nsecurity = true\n",
    );
    repo.write(".semgrep.yml", "rules: []\n");
    repo.write("new.py", SIMPLE);
    repo.git(&["add", "."]);
    assert!(
        repo.git(&["commit", "-qm", "test: add scope"])
            .status
            .success()
    );
    let bin = git_only(&repo);
    symlink("/usr/bin/true", bin.join("km")).unwrap();
    symlink("/usr/bin/true", bin.join("semgrep")).unwrap();
    (repo, bin)
}

#[test]
fn ci_keeps_missing_scanners_alongside_a_health_failure() {
    use std::os::unix::fs::symlink;
    let (repo, bin) = scanner_repo();
    repo.write("trivy.yaml", "{}\n");
    repo.write("Dockerfile", "FROM scratch\n");
    repo.git(&["add", "."]);
    assert!(
        repo.git(&["commit", "-qm", "test: include Trivy"])
            .status
            .success()
    );
    std::fs::remove_file(bin.join("semgrep")).unwrap();
    let path = format!("PATH={}", bin.display());
    let run = |flag: &str| {
        let mut cmd = vec![
            "env",
            &path,
            env!("CARGO_BIN_EXE_ariki"),
            "ci",
            "--strict",
            "--base",
            "HEAD~2",
            flag,
        ];
        if flag == "--json" {
            cmd.push("--health-details");
        }
        let out = repo.run(&cmd, None);
        assert_eq!(out.status.code(), Some(1), "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    let incomplete: Value = serde_json::from_str(&run("--json")).unwrap();
    assert_eq!(incomplete["status"], "incomplete");
    assert_eq!(incomplete["steps"][0]["tool"], "opengrep/semgrep");
    assert_eq!(incomplete["steps"][1]["tool"], "trivy");
    let checks = incomplete["health_checks"].as_array().unwrap();
    assert!(checks.iter().any(|row| row["check"] == "score"));
    assert!(checks.iter().all(|row| row["provider"] == "km"
        && row["status"] == "passed"
        && row["duration_ms"].is_u64()));

    std::fs::remove_file(bin.join("km")).unwrap();
    symlink("/usr/bin/false", bin.join("km")).unwrap();
    let failed: Value = serde_json::from_str(&run("--json")).unwrap();
    assert_eq!(failed["schema_version"], 1);
    assert_eq!(failed["status"], "failed");
    assert_eq!(failed["steps"][0]["status"], "failed");
    assert!(failed["steps"][0]["tool"].is_null());
    assert!(
        failed["health_checks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["provider"] == "km"
                && row["check"] == "score"
                && row["status"] == "failed")
    );
    for (index, tool) in [(1, "opengrep/semgrep"), (2, "trivy")] {
        let step = &failed["steps"][index];
        assert_eq!(step["status"], "unavailable");
        assert_eq!(step["tool"], tool);
        assert_eq!(step["cached"], false);
    }
    let text = run("--fresh");
    assert!(
        text.contains("FAILED") && text.contains("opengrep/semgrep") && text.contains("trivy"),
        "{text}"
    );
}

#[test]
fn strict_ci_rechecks_optional_scanner_before_signoff() {
    let (repo, bin) = scanner_repo();
    let engine = bin.join("semgrep");
    let path = format!("PATH={}", bin.display());
    let run = || {
        repo.run(
            &[
                "env",
                &path,
                env!("CARGO_BIN_EXE_ariki"),
                "ci",
                "--strict",
                "--json",
                "--base",
                "HEAD^",
            ],
            None,
        )
    };
    let pass = run();
    assert!(pass.status.success(), "{pass:?}");
    std::fs::remove_file(engine).unwrap();
    let out = run();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["status"], "incomplete");
    assert_eq!(value["steps"][0]["tool"], "opengrep/semgrep");
    assert_eq!(value["steps"][0]["cached"], false);
    assert_eq!(
        value["skipped"][0],
        json!({"name":"secrets","reason":"disabled"})
    );
}

#[cfg(unix)]
#[test]
fn progressive_lint_reads_the_index_even_on_partial_stages() {
    let repo = Repo::with_sources(&[(" déjà.rb", "old\n")]);
    let run = rubocop_fixture(&repo);
    partial_stage(&repo, &run);
}

#[cfg(unix)]
fn rubocop_fixture(repo: &Repo) -> impl Fn(&[&str]) -> (bool, String) + '_ {
    use std::os::unix::fs::PermissionsExt;
    // A local fixture gives identical findings for both snapshots except when
    // the reported source changes. No Ruby installation or real hooks needed.
    let bin = repo.data.path().join("bin");
    std::fs::create_dir(&bin).unwrap();
    let parser = bin.join("ruby");
    std::fs::write(&parser, "#!/bin/sh\necho '[]'\n").unwrap();
    std::fs::set_permissions(&parser, std::fs::Permissions::from_mode(0o755)).unwrap();
    let tool = bin.join("rubocop");
    std::fs::write(&tool, r#"#!/bin/sh
case "$*" in
  *--stdin*) ;;
  *) echo 'strict lint'; exit 1;;
esac
read -r source
if [ "$source" = broken ]; then exit 2; fi
echo 'configuration notice' >&2
echo '{"summary":{"target_file_count":1,"inspected_file_count":1,"offense_count":1},"files":[{"path":" déjà.rb","offenses":[{"cop_name":"Style/Example","severity":"convention","message":"example","location":{"start_line":1,"start_column":1}}]}]}'
exit 1
"#).unwrap();
    std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    move |args: &[&str]| {
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
        let out = repo.run(
            &["env", &format!("PATH={path}"), env!("CARGO_BIN_EXE_ariki")]
                .into_iter()
                .chain(args.iter().copied())
                .collect::<Vec<_>>(),
            None,
        );
        let report = format!("{}{}", String::from_utf8_lossy(&out.stdout), stderr(&out));
        (out.status.success(), report)
    }
}

#[cfg(unix)]
fn partial_stage(repo: &Repo, run: &impl Fn(&[&str]) -> (bool, String)) {
    let stage = || run(&["check", "--stage"]);
    repo.write(" déjà.rb", "old\n\n");
    assert!(repo.git(&["add", " déjà.rb"]).status.success());
    assert!(stage().1.contains("strict lint"));
    repo.write(".ariki.toml", "[gate]\nprogressive_lint = [\"rubocop\"]\n");
    repo.write(" déjà.rb", "new\n");
    let (ok, detail) = stage();
    assert!(ok && detail.contains("inherited"), "{detail}");
    assert!(
        detail.contains("progressive lint reads the index"),
        "{detail}"
    );
    assert!(repo.git(&["add", " déjà.rb"]).status.success());
    repo.write(" déjà.rb", "old\n");
    let (ok, detail) = stage();
    assert!(!ok && detail.contains("Style/Example"), "{detail}");
    repo.write(" déjà.rb", "broken\n");
    assert!(repo.git(&["add", " déjà.rb"]).status.success());
    assert!(stage().1.contains("Cannot run RuboCop"));
}

#[cfg(unix)]
#[test]
fn progressive_lint_compares_the_pushed_commit_with_its_base() {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    assert!(repo.git(&["init", "-q", "-b", "main"]).status.success());
    repo.write(".ariki.toml", "[gate]\nprogressive_lint = [\"rubocop\"]\n");
    let commit = |text| {
        repo.write(" déjà.rb", text);
        assert!(repo.git(&["add", "."]).status.success());
        let out = repo.git(&["commit", "-qm", "test: update example"]);
        assert!(out.status.success(), "{}", stderr(&out));
    };
    commit("old\n");
    assert!(repo.git(&["checkout", "-qb", "feature"]).status.success());
    let run = rubocop_fixture(&repo);
    commit("old\n\n");
    assert!(repo.git(&["checkout", "-q", "main"]).status.success());
    commit("fixed on main\n");
    assert!(repo.git(&["checkout", "-q", "feature"]).status.success());
    let (_, report) = run(&["push-check", "--base", "main"]);
    assert!(report.contains("inherited"), "{report}");
    commit("changed\n");
    let (ok, json) = run(&["ci", "--base", "main", "--json", "--health-details"]);
    assert!(!ok && !json.contains("Style/Example") && !json.contains("déjà"));
    let value: Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["status"], "failed");
    let row = &value["health_checks"][0];
    assert_eq!(row["provider"], "rubocop");
    assert_eq!(row["check"], "progressive_lint");
    assert_eq!(row["status"], "failed");
    for command in ["push-check", "ci"] {
        let (ok, report) = run(&[command, "--base", "main"]);
        assert!(!ok && report.contains("Style/Example"), "{report}");
    }
}

#[test]
fn guard_diagnostics_separate_project_decisions_from_static_help() {
    let repo = Repo::new();
    repo.write(
        ".ariki.toml",
        "[guard]\nextra_deny = ['other','private_marker']\n",
    );
    let call = |args: &[&str], status| {
        let out = repo.run(args, None);
        assert_eq!(out.status.code(), Some(status));
        assert!(!String::from_utf8_lossy(&out.stdout).contains("private_marker"));
        serde_json::from_slice::<Value>(&out.stdout).unwrap()
    };
    let blocked = call(&["ariki", "guard", "touch private_marker", "--json"], 1);
    assert_eq!(blocked["source"], "project");
    assert_eq!(blocked["requires_human"], true);
    assert!(blocked["message"].as_str().unwrap().contains("#2"));
    assert_eq!(blocked["next_action"], "review_policy");
    assert_eq!(blocked["decision"], "deny");
    assert!(!repo.path("private_marker").exists());
    let allowed = call(&["ariki", "guard", "--json", "touch public_marker"], 0);
    assert_eq!(allowed["decision"], "allow");
    assert!(allowed["code"].is_null() && !repo.path("public_marker").exists());
    let ask = call(&["ariki", "guard", "--json", "sudo -v"], 1);
    assert_eq!(ask["requires_human"], true);
    repo.write(".ariki.toml", "invalid = [");
    let help = call(&["ariki", "explain", "guard.extra-deny", "--json"], 0);
    assert_eq!(help["code"], blocked["code"]);
    assert!(!help["message"].as_str().unwrap().contains("#2"));
    let unknown = repo.run(&["ariki", "explain", "private_marker"], None);
    assert!(!unknown.status.success());
    assert!(!String::from_utf8_lossy(&unknown.stderr).contains("private_marker"));
}

#[test]
fn guard_configuration_errors_keep_project_patterns_private() {
    let repo = Repo::new();
    repo.write(".ariki.toml", "[guard]\nextra_deny = ['private_marker'\n");
    for args in [
        &["ariki", "guard", "git status"][..],
        &["ariki", "guard", "--json", "git status"][..],
    ] {
        let out = repo.run(args, None);
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let error = String::from_utf8_lossy(&out.stderr);
        assert!(error.contains("No guard decision"));
        assert!(error.contains(".ariki.toml"));
        assert!(!error.contains("private_marker"));
    }
}

#[test]
fn hook_warns_privately_and_keeps_default_rules_on_bad_config() {
    let repo = Repo::new();
    repo.write(".ariki.toml", "[guard]\nextra_deny = 'private_marker'\n");
    let payload = json!({
        "cwd": repo.dir.path(), "tool_name": "Bash",
        "tool_input": {"command": "git push --force origin topic"}
    });
    let out = repo.run(
        &["ariki", "hook", "codex", "pre-tool"],
        Some(&payload.to_string()),
    );
    let response = String::from_utf8_lossy(&out.stdout);
    assert!(response.contains("deny"));
    assert!(stderr(&out).contains("using defaults"));
    assert!(!response.contains("private_marker"));
    assert!(!stderr(&out).contains("private_marker"));
}

#[path = "support/sync.rs"]
mod sync;

#[path = "support/handoff.rs"]
mod handoff;

#[path = "support/telemetry_storage.rs"]
mod telemetry_storage;

#[test]
fn unrelated_histories_never_publish_fallback_measurements() {
    let repo = Repo::with_sources(&[("example.py", SIMPLE)]);
    let target = repo.git(&["commit-tree", "HEAD^{tree}", "-m", "isolated"]);
    assert!(target.status.success());
    let base = String::from_utf8(target.stdout).unwrap();
    repo.write(".ariki.toml", "[gate]\nprogressive_duplication = true\n");
    assert!(repo.git(&["add", ".ariki.toml"]).status.success());
    assert!(
        repo.git(&["commit", "-qm", "test: progressive checks"])
            .status
            .success()
    );
    let result = repo.run(
        &[
            "ariki",
            "ci",
            "--base",
            base.trim(),
            "--json",
            "--health-details",
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(1), "{result:?}");
    let json: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(json["status"], "failed");
    let rows = json["health_checks"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["provider"], "git");
    assert_eq!(rows[0]["check"], "comparison_base");
    assert_eq!(rows[0]["status"], "failed");
}
