use super::{Repo, Value, json};

const ARGS: &[&str] = &["ariki", "doctor", "--hooks", "--codex-inventory-stdin"];
const PROFILE: &str = ".codex/hooks.json";

fn row(repo: &Repo) -> Value {
    json!({"cwd":repo.dir.path().canonicalize().unwrap(),"errors":[],"warnings":[],"hooks":[]})
}

#[test]
fn doctor_inventory_reads_mixed_groups_without_disclosing_or_changing_them() {
    let repo = Repo::new();
    let mut config = repo.json(PROFILE);
    let handlers = config["hooks"]["PreToolUse"][0]["hooks"]
        .as_array_mut()
        .unwrap();
    handlers.insert(0, json!({"type":"command","command":"touch PRIVATE"}));
    let before = config.to_string();
    repo.write(PROFILE, &before);
    let file = repo.path(PROFILE).canonicalize().unwrap();
    let mut data = row(&repo);
    let entry = |i, trust| {
        json!({"source":"project","sourcePath":file,
        "key":format!("{}:pre_tool_use:0:{i}",file.display()), "eventName":"preToolUse",
        "handlerType":"command","enabled":true,"trustStatus":trust,"statusMessage":"PRIVATE"})
    };
    data["hooks"] = json!([entry(0, "trusted"), entry(1, "modified")]);
    let out = repo.run(ARGS, Some(&data.to_string()));
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("Command safety (project 0/1): listed, enabled, command unverified, slot trust: modified"),
        "{text}"
    );
    assert!(text.contains("Execution and enforcement unknown"));
    assert!(
        !text.contains("PRIVATE")
            && !text.contains("trusted")
            && !text.contains(file.to_str().unwrap())
    );
    assert!(out.stderr.is_empty());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
    assert!(!repo.path("PRIVATE").exists());
}

#[test]
fn doctor_inventory_rejects_incomplete_wrong_or_excess_input_privately() {
    let repo = Repo::new();
    let valid = row(&repo).to_string();
    let limit = 256 * 1024;
    let full = format!("{valid}{}", " ".repeat(limit - valid.len()));
    assert!(repo.run(ARGS, Some(&full)).status.success());
    let reject = |input: &str| {
        let out = repo.run(ARGS, Some(input));
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("PRIVATE"));
    };
    reject(&format!("{full} "));
    reject(&format!("{valid}{valid}"));
    reject("PRIVATE");
    reject("");
    for (key, value) in [
        ("cwd", json!("/PRIVATE")),
        ("hooks", json!([null])),
        ("warnings", json!(["PRIVATE"])),
        ("errors", json!(["PRIVATE"])),
    ] {
        let mut data = row(&repo);
        data[key] = value;
        reject(&data.to_string());
    }
}

#[test]
fn doctor_inventory_requires_explicit_read_only_mode() {
    let repo = Repo::new();
    for args in [
        &["--fix"][..],
        &["--approve-commands", "example"],
        &["--forget-commands"],
        &["--retired-hook", "/example"],
    ] {
        let out = repo.run(&[ARGS, args].concat(), None);
        assert_eq!(out.status.code(), Some(2));
    }
    assert_eq!(
        repo.run(&["ariki", "doctor", "--codex-inventory-stdin"], None)
            .status
            .code(),
        Some(2)
    );
}

#[test]
fn doctor_inventory_distinguishes_user_and_project_trust_at_the_same_position() {
    let repo = Repo::new();
    let project = repo.path(PROFILE).canonicalize().unwrap();
    let user = repo.data.path().join(PROFILE);
    std::fs::create_dir_all(user.parent().unwrap()).unwrap();
    let config = std::fs::read(&project).unwrap();
    std::fs::write(&user, &config).unwrap();
    let entry = |path: &std::path::Path, source: &str, trust: &str| {
        json!({"source":source,"sourcePath":path,"key":format!("{}:pre_tool_use:0:0",path.display()),
            "eventName":"preToolUse","handlerType":"command","enabled":true,
            "trustStatus":trust,"command":"ariki hook codex pre-tool","statusMessage":"PRIVATE"})
    };
    let mut data = row(&repo);
    data["hooks"] = json!([
        entry(&user, "user", "untrusted"),
        entry(&project, "project", "trusted")
    ]);
    let out = repo.run(ARGS, Some(&data.to_string()));
    assert!(out.status.success() && out.stderr.is_empty());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("Command safety (project 0/0): listed, enabled, trust: trusted"));
    assert!(text.contains("Command safety (user 0/0): listed, enabled, trust: untrusted"));
    assert_eq!(text.matches("Command safety").count(), 2);
    assert!(!text.contains("PRIVATE") && !text.contains("ariki hook codex"));
    for file in [user, project] {
        assert!(!text.contains(file.to_str().unwrap()));
        assert_eq!(std::fs::read(file).unwrap(), config);
    }
}

#[test]
fn doctor_inventory_identifies_an_invalid_user_profile_privately() {
    let repo = Repo::new();
    let path = repo.data.path().join(PROFILE);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{PRIVATE").unwrap();
    let out = repo.run(ARGS, Some(&row(&repo).to_string()));
    let error = String::from_utf8(out.stderr).unwrap();
    assert!(!out.status.success());
    assert!(error.contains("user settings: invalid JSON"), "{error}");
    assert!(!error.contains("PRIVATE") && !error.contains(path.to_str().unwrap()));
}

#[test]
fn doctor_reports_invalid_and_ambiguous_handlers_as_problems() {
    let repo = Repo::new();
    let mut data = repo.json(PROFILE);
    data["hooks"]["Stop"][0]["hooks"][0]
        .as_object_mut()
        .unwrap()
        .remove("type");
    data["hooks"]["PreToolUse"][0]["hooks"][0]["command"] = json!("exec ariki hook codex pre-tool");
    repo.write(PROFILE, &data.to_string());
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(out.status.code(), Some(1));
    for label in ["invalid handler (review)", "ambiguous launcher (review)"] {
        assert!(text.contains(label), "{text}");
    }
}

#[test]
fn doctor_checks_quoted_paths_with_arguments_without_running_them() {
    let repo = Repo::new();
    for quote in ["'", "\""] {
        let path = repo.dir.path().join("missing tool/ariki");
        let cmd = format!("{quote}{}{quote} hook codex stop", path.display());
        let mut data = repo.json(PROFILE);
        data["hooks"]["Stop"][0]["hooks"][0]["command"] = json!(cmd);
        repo.write(PROFILE, &data.to_string());
        let out = repo.run(&["ariki", "doctor", "--hooks"], None);
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(text.contains("absolute hook paths missing"), "{text}");
    }
}

#[test]
fn doctor_distinguishes_invalid_containers_from_missing_hooks() {
    let repo = Repo::new();
    for config in [json!({"hooks":[]}), json!({"hooks":{"Stop":{}}})] {
        repo.write(PROFILE, &config.to_string());
        let out = repo.run(&["ariki", "doctor", "--hooks"], None);
        assert_eq!(out.status.code(), Some(1));
        assert!(
            String::from_utf8(out.stdout)
                .unwrap()
                .contains("stop: invalid handler (review)")
        );
    }
}
