use super::{Repo, Value, json, stderr};
use std::fs;

fn report(repo: &Repo, code: i32) -> Value {
    let out = repo.run(&["ariki", "sync", "--check", "--json"], None);
    assert_eq!(out.status.code(), Some(code), "{}", stderr(&out));
    assert!(out.stderr.is_empty());
    let doc: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["schema"], 1);
    assert_eq!(doc["version"], env!("CARGO_PKG_VERSION"));
    assert!(!doc.to_string().contains("PRIVATE"));
    doc
}

fn empty() -> Repo {
    let repo = Repo {
        dir: tempfile::tempdir().unwrap(),
        data: tempfile::tempdir().unwrap(),
    };
    assert!(repo.git(&["init", "-q"]).status.success());
    repo
}

#[test]
fn sync_checks_only_existing_agents_and_never_applies() {
    let repo = empty();
    assert_eq!(report(&repo, 2)["status"], "unknown");
    let path = ".codex/hooks.json";
    ariki::wiring::install(ariki::adapters::Agent::Codex, repo.dir.path()).unwrap();
    let current = report(&repo, 0);
    assert_eq!(current["status"], "current");
    assert_eq!(current["checked"], json!(["codex"]));
    let mut data = repo.json(path);
    data["hooks"].as_object_mut().unwrap().remove("Stop");
    data["private"] = json!("PRIVATE");
    let before = data.to_string();
    repo.write(path, &before);
    let pending = report(&repo, 1);
    assert_eq!(pending["status"], "pending");
    assert_eq!(pending["changes"][0]["id"], "codex.stop");
    assert_eq!(pending, report(&repo, 1));
    assert_eq!(fs::read_to_string(repo.path(path)).unwrap(), before);
    assert!(!repo.path(".claude").exists());
    assert!(!repo.path("AGENTS.md").exists());
    assert!(!repo.run(&["ariki", "sync"], None).status.success());
}

#[test]
fn sync_unknown_overrides_pending_and_keeps_evidence_private() {
    let repo = empty();
    let path = ".codex/hooks.json";
    ariki::wiring::install(ariki::adapters::Agent::Codex, repo.dir.path()).unwrap();
    let mut data = repo.json(path);
    data["hooks"]["Stop"][0]["hooks"][0]["timeout"] = json!(777);
    data["hooks"]
        .as_object_mut()
        .unwrap()
        .remove("SessionStart");
    repo.write(path, &data.to_string());
    assert_eq!(report(&repo, 2)["changes"][0]["id"], "codex.session-start");
    let text = repo.run(&["ariki", "sync", "--check"], None);
    assert_eq!(text.status.code(), Some(2));
    let text = String::from_utf8(text.stdout).unwrap();
    assert!(text.contains("Review: codex"));
    assert!(text.contains("Not detected: git"));
    assert!(text.contains("codex.session-start"));
    assert_eq!(report(&repo, 2)["unknown"], json!(["codex"]));
    repo.write(path, r#"{"hooks":[]}"#);
    assert_eq!(report(&repo, 2)["unknown"], json!(["codex"]));
    repo.write(path, "PRIVATE");
    assert_eq!(report(&repo, 2)["status"], "unknown");
    assert_eq!(fs::read_dir(repo.path(".codex")).unwrap().count(), 1);
    fs::remove_file(repo.path(path)).unwrap();
    std::os::unix::fs::symlink("missing", repo.path(path)).unwrap();
    assert_eq!(report(&repo, 2)["unknown"], json!(["codex"]));
}

#[test]
fn sync_reports_missing_named_hooks_and_conflicts() {
    if !super::has_km() {
        return;
    }
    let repo = Repo::new();
    let key = "hook.ariki-stage.command";
    assert_eq!(report(&repo, 0)["status"], "current");
    if !repo.git(&["config", "--get", key]).status.success() {
        return;
    }
    assert!(
        repo.git(&["config", "--remove-section", "hook.ariki-index"])
            .status
            .success()
    );
    let pending = report(&repo, 1);
    assert!(
        pending["changes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["id"] == "git.ariki-index")
    );
    assert!(repo.git(&["config", key, "PRIVATE"]).status.success());
    let conflict = report(&repo, 2);
    assert_eq!(conflict["unknown"], json!(["git"]));
    assert_eq!(conflict["changes"], pending["changes"]);
}

#[test]
fn each_client_is_detected_independently() {
    for agent in ariki::adapters::Agent::ALL {
        let repo = empty();
        ariki::wiring::install(agent, repo.dir.path()).unwrap();
        let before = fs::read(repo.path(".git/config")).unwrap();
        let doc = report(&repo, 0);
        assert_eq!(doc["checked"], json!([agent.name()]));
        assert_eq!(doc["not_detected"].as_array().unwrap().len(), 4);
        assert_eq!(fs::read(repo.path(".git/config")).unwrap(), before);
        let path = ariki::wiring::hook_file(agent);
        let mut data = repo.json(path);
        let (block, key) = match agent {
            ariki::adapters::Agent::Cursor => ("hooks", "stop"),
            ariki::adapters::Agent::Agy => ("ariki-stop", "Stop"),
            _ => ("hooks", "Stop"),
        };
        data[block].as_object_mut().unwrap().remove(key).unwrap();
        repo.write(path, &data.to_string());
        let pending = report(&repo, 1);
        assert_eq!(
            pending["changes"][0]["id"],
            format!("{}.stop", agent.name())
        );
        assert_eq!(repo.json(path), data);
    }
}

#[test]
fn an_absolute_launcher_keeps_missing_registrations_visible() {
    let repo = empty();
    fs::create_dir(repo.path(".codex")).unwrap();
    let profile = json!({"hooks":{"PreToolUse":[{"hooks":[{"type":"command","command":"/opt/PRIVATE/bin/ariki hook codex pre-tool"}]}]}});
    repo.write(".codex/hooks.json", &profile.to_string());
    let doc = report(&repo, 2);
    assert_eq!(doc["checked"], json!(["codex"]));
    assert_eq!(doc["unknown"], json!(["codex"]));
    let missing = doc["changes"].as_array().unwrap();
    assert_eq!(missing.len(), 3);
    assert!(missing.iter().any(|row| row["id"] == "codex.stop"));
    assert_eq!(repo.json(".codex/hooks.json"), profile);
}

#[test]
fn duplicate_handlers_require_review_and_keep_missing_siblings() {
    let repo = empty();
    fs::create_dir(repo.path(".codex")).unwrap();
    let handler = json!({"type":"command","command":"ariki hook codex pre-tool"});
    let profile = json!({"hooks":{"PreToolUse":[{"hooks":[handler,handler]}]}});
    repo.write(".codex/hooks.json", &profile.to_string());
    let doc = report(&repo, 2);
    assert_eq!(doc["unknown"], json!(["codex"]));
    assert_eq!(doc["changes"].as_array().unwrap().len(), 3);
    assert_eq!(repo.json(".codex/hooks.json"), profile);
}
