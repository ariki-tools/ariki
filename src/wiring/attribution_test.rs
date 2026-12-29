use super::*;
use serde_json::json;
use tempfile::tempdir;

#[test]
fn default_omits_only_automatic_credits() {
    let root = tempdir().unwrap();
    assert_eq!(policy(root.path()).unwrap(), Attribution::Omit);
    let mut data = json!({"attribution":{"commit":"Team","sessionUrl":true},"other":true});
    claude(&mut data, Attribution::Omit).unwrap();
    assert_eq!(
        data["attribution"],
        json!({"commit":"Team","sessionUrl":true,"pr":""})
    );
    claude(&mut data, Attribution::Client).unwrap();
    assert_eq!(
        data,
        json!({"attribution":{"commit":"Team","sessionUrl":true},"other":true})
    );
}

#[test]
fn shared_instructions_are_reversible_and_idempotent() {
    for agent in [Agent::Codex, Agent::Cursor, Agent::Agy] {
        let dir = tempdir().unwrap();
        let path = dir.path().join("AGENTS.md");
        fs::write(&path, "Keep this.\r\n").unwrap();
        for mode in [Attribution::Omit, Attribution::Omit, Attribution::Preserve] {
            instructions(dir.path(), &[agent], mode).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!(
                "Keep this.\r\n\r\n\r\n## Commit attribution\r\n\r\n{RULE} <!-- ariki:attribution -->\r\n"
            )
        );
        instructions(dir.path(), &[agent], Attribution::Client).unwrap();
        assert_eq!(fs::read_to_string(path).unwrap(), "Keep this.\r\n");
    }
}

#[test]
fn claude_round_trip_through_project_settings() {
    let root = tempdir().unwrap();
    let dir = root.path();
    let path = dir.join(".claude/settings.json");
    for mode in ["preserve", "omit", "client"] {
        fs::write(
            dir.join(".ariki.toml"),
            format!("[commit]\nagent_attribution = '{mode}'"),
        )
        .unwrap();
        crate::wiring::install(Agent::Claude, dir).unwrap();
        let data = crate::wiring::read_settings(&path).unwrap();
        assert!(data["hooks"]["Stop"].is_array());
        if mode == "omit" {
            assert_eq!(
                data["attribution"],
                json!({"commit":"","pr":"","sessionUrl":false})
            );
        } else {
            assert!(data.get("attribution").is_none());
        }
    }
}

#[test]
fn malformed_preferences_fail_before_scaffolding() {
    let root = tempdir().unwrap();
    let dir = root.path();
    fs::write(
        dir.join(".ariki.toml"),
        "[commit]\nagent_attribution='invalid'",
    )
    .unwrap();
    assert!(crate::install::configure(dir, &[Agent::Codex], false, false).is_err());
    assert!(!dir.join(".codex").exists());
    assert!(!dir.join("AGENTS.md").exists());
}

#[test]
fn invalid_settings_are_not_replaced() {
    let dir = tempdir().unwrap();
    let path = dir.path().join(".claude/settings.json");
    let settings = json!({"attribution":{"pr":42}});
    crate::wiring::write_json(&path, &settings).unwrap();
    assert!(crate::install::configure(dir.path(), &[Agent::Claude], false, false).is_err());
    assert_eq!(crate::wiring::read_settings(&path).unwrap(), settings);
    assert!(!dir.path().join(".ariki.toml").exists());
}

#[test]
fn linked_instructions_are_not_followed() {
    let root = tempdir().unwrap();
    let dir = root.path();
    let target = dir.join("outside");
    std::os::unix::fs::symlink(&target, dir.join("AGENTS.md")).unwrap();
    fs::write(dir.join(".kimun.toml"), "").unwrap();
    let log = crate::install::configure(dir, &[Agent::Cursor], false, false).unwrap();
    assert!(log.iter().any(|line| line.contains("linked AGENTS.md")));
    assert!(!target.exists());
    assert!(dir.join(".cursor/hooks.json").exists());
    fs::write(&target, "Original").unwrap();
    crate::install::configure(dir, &[Agent::Cursor], false, false).unwrap();
    assert!(dir.join("AGENTS.md").is_symlink());
    assert_eq!(fs::read_to_string(target).unwrap(), "Original");
}

#[test]
fn legacy_claude_preference_survives_reinstall() {
    for legacy in [false, true] {
        let original = json!({"includeCoAuthoredBy":legacy});
        let mut data = original.clone();
        claude(&mut data, Attribution::Omit).unwrap();
        assert_eq!(data, original);
    }
}

#[test]
fn shared_claude_link_works_without_replacement() {
    let temp = tempdir().unwrap();
    let dir = temp.path();
    fs::write(dir.join("AGENTS.md"), "Keep me.\n").unwrap();
    let link = dir.join("CLAUDE.md");
    std::os::unix::fs::symlink("AGENTS.md", &link).unwrap();
    fs::write(dir.join(".kimun.toml"), "").unwrap();
    crate::install::configure(dir, &[Agent::Claude], false, false).unwrap();
    assert!(link.is_symlink());
    assert_eq!(fs::read_to_string(link).unwrap(), "Keep me.\n");
}

#[test]
fn preserves_existing_claude_only_guidance() {
    let temp = tempdir().unwrap();
    let root = temp.path();
    fs::write(root.join("CLAUDE.md"), "Project instructions").unwrap();
    fs::write(root.join(".kimun.toml"), "").unwrap();
    let log = crate::install::configure(root, &[Agent::Codex], false, false).unwrap();
    assert!(log.iter().any(|line| line.contains("Create AGENTS.md")));
    assert!(!root.join("AGENTS.md").exists());
}

#[test]
fn protect_edited_sections_and_restore_exact_bytes() {
    let text = "## Do not\n- Rewrite history.";
    let new = guide::edit(text, Attribution::Omit).unwrap();
    assert!(new.contains("\n\n## Commit attribution\n\n- Omit"));
    assert_eq!(guide::edit(&new, Attribution::Client).unwrap(), text);
    let edited = new.replace("Omit", "Review");
    assert_eq!(guide::edit(&edited, Attribution::Omit), None);
    assert_eq!(guide::edit(&edited, Attribution::Client), None);
}
