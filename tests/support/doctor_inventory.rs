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
    handlers.insert(
        0,
        json!({"type":"command","command":"touch PRIVATE","timeout":555}),
    );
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
        text.contains("Configured timeout 10s · Command safety (project 0/1): listed, enabled, command unverified, slot trust: modified"),
        "{text}"
    );
    assert!(text.contains("Execution and enforcement unknown"));
    assert!(!text.contains("555"));
    assert!(text.contains("Review the matching slot in /hooks."));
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

const OUTCOMES: &[&str] = &["ariki", "doctor", "--hooks", "--codex-events-stdin"];

#[test]
fn doctor_distinguishes_a_block_from_a_failed_neighbor() {
    let repo = Repo::new();
    let mut inventory = row(&repo);
    let hook = json!({"source":"user","sourcePath":"/PRIVATE/hooks.json",
        "eventName":"preToolUse", "handlerType":"command", "enabled":true,
        "displayOrder":2, "key":"/PRIVATE/hooks.json:pre_tool_use:1:3",
        "trustStatus":"trusted", "command":"touch PRIVATE"});
    inventory["hooks"] = json!([hook]);
    let mut run = hook.clone();
    run["durationMs"] = json!(4);
    run["entries"] = json!([{"kind":"error","text":"hook exited with code 5"}]);
    let event = |status, order| {
        let mut copy = run.clone();
        copy["status"] = json!(status);
        copy["displayOrder"] = json!(order);
        json!({"method":"hook/completed","params":{"run":copy}})
    };
    let data = json!({"inventory":inventory, "events":[event("blocked",1),event("failed",2),event("PRIVATE",3)]});
    let out = repo.run(OUTCOMES, Some(&data.to_string()));
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(out.status.success() && out.stderr.is_empty());
    assert!(text.contains("blocked · duration_ms 4 · reported_exit unknown · candidate unknown"));
    assert!(text.contains("failed · duration_ms 4 · reported_exit 5 · candidate 1/3"));
    assert!(!text.contains("PRIVATE") && !repo.path("PRIVATE").exists());
}

#[test]
fn doctor_rejects_mixed_streams_and_repairs_before_printing() {
    let repo = Repo::new();
    let inventory = row(&repo);
    let event = json!({"method":"hook/completed","params":{"run":{"status":"failed"}}});
    for events in [
        json!([]),
        json!([event,{"method":"PRIVATE"}]),
        json!(vec![event; 257]),
    ] {
        let data = json!({"inventory":inventory,"events":events});
        let out = repo.run(OUTCOMES, Some(&data.to_string()));
        assert!(!out.status.success() && out.stdout.is_empty());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("PRIVATE"));
    }
    for flags in [
        &["--fix"][..],
        &["--forget-commands"],
        &["--codex-inventory-stdin"],
        &["--approve-commands", "example"],
        &["--retired-hook", "/example"],
    ] {
        let out = repo.run(&[OUTCOMES, flags].concat(), None);
        assert_eq!(out.status.code(), Some(2));
    }
}

#[test]
fn doctor_reports_matching_custom_slots_without_printing_commands() {
    let repo = Repo::new();
    let profile = json!({"hooks":{"PreToolUse":[{"matcher":"PRIVATE","hooks":[
        {"type":"command","command":"touch PRIVATE"}]}]}})
    .to_string();
    for file in [PROFILE, ".claude/settings.json"] {
        repo.write(file, &profile);
        let path = repo.data.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, &profile).unwrap();
    }
    let out = repo.run(&["ariki", "doctor", "--hooks"], None);
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        text.matches("matching command and matcher at project 0/0 and user 0/0")
            .count(),
        2
    );
    assert!(!text.contains("PRIVATE") && !repo.path("PRIVATE").exists());
}

#[test]
fn doctor_does_not_compare_a_home_checkout_with_itself() {
    let repo = Repo::new();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_ariki"))
        .args(["doctor", "--hooks"])
        .current_dir(repo.dir.path())
        .envs([
            ("HOME", repo.dir.path()),
            ("ARIKI_DATA_DIR", repo.data.path()),
        ])
        .output()
        .unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("stop: registered"), "{text}");
    assert!(!text.contains("possible overlap") && !text.contains("matching command and matcher"));
}

#[test]
fn doctor_stream_is_explicit_and_read_only() {
    let repo = Repo::new();
    let args = ["ariki", "doctor", "--hooks", "--codex-stream-stdin"];
    for extra in [
        &["--fix"][..],
        &["--retired-hook", "/example"],
        &["--approve-commands", "example"],
        &["--forget-commands"],
        &["--codex-events-stdin"],
        &["--codex-inventory-stdin"],
    ] {
        assert_eq!(
            repo.run(&[&args[..], extra].concat(), None).status.code(),
            Some(2)
        );
    }
    assert_eq!(
        repo.run(&["ariki", "doctor", "--codex-stream-stdin"], None)
            .status
            .code(),
        Some(2)
    );
    let input = format!("{}\n{{\"method\":\"PRIVATE\"}}\n", row(&repo));
    let out = repo.run(&args, Some(&input));
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&out.stderr).contains("PRIVATE"));
}

#[test]
fn doctor_stream_reports_each_pair_before_end_of_input() {
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    let repo = Repo::new();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ariki"))
        .args(["doctor", "--hooks", "--codex-stream-stdin"])
        .current_dir(repo.dir.path())
        .envs([
            ("HOME", repo.data.path()),
            ("ARIKI_DATA_DIR", repo.data.path()),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            tx.send(line.unwrap()).unwrap();
        }
    });
    writeln!(input, "{}", row(&repo)).unwrap();
    for (method, status) in [("hook/started", "running"), ("hook/completed", "failed")] {
        let msg = json!({"method":method,"params":{"threadId":"PRIVATE","run":{
           "eventName":"sessionStart","scope":"thread","id":"PRIVATE","displayOrder":1,
           "handlerType":"command","executionMode":"sync","source":"user","sourcePath":"/PRIVATE/hooks.json",
           "startedAt":1,"status":status,"entries":[{"kind":"error","text":"hook exited with code 5"}]}}});
        writeln!(input, "{msg}").unwrap();
    }
    let first = rx.recv_timeout(std::time::Duration::from_secs(5));
    drop(input);
    assert!(child.wait().unwrap().success());
    worker.join().unwrap();
    let line = first.unwrap();
    assert!(line.contains("reported_exit 5") && !line.contains("PRIVATE"));
    assert!(rx.recv().unwrap().contains("1 paired"));
}

#[test]
fn doctor_inventory_without_slots_omits_slot_advice() {
    let repo = Repo::new();
    repo.write(PROFILE, "{}");
    let out = repo.run(ARGS, Some(&row(&repo).to_string()));
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("No direct Ariki command slots found."));
    assert!(!text.contains("Review the matching slot"));
    assert!(!text.contains("configured timeout"));
}
