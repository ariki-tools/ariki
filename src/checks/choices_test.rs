use super::*;
use std::process::Command;

#[test]
fn a_config_name_matches_a_file_or_a_folder_and_a_path_matches_its_end() {
    assert!(named("buf.yaml", "buf.yaml") && named("api/buf.yaml", "buf.yaml"));
    assert!(named(".opengrep/sql.yml", ".opengrep"));
    assert!(!named("docs/buf.yaml.md", "buf.yaml"));
    assert!(named(".github/zizmor.yml", ".github/zizmor.yml"));
    assert!(named("svc/.github/zizmor.yml", ".github/zizmor.yml"));
    assert!(!named("zizmor.yml.bak", ".github/zizmor.yml"));
}

#[test]
fn the_repository_tells_which_tools_it_chose() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(
        Command::new("git")
            .args(["init", "-q"])
            .current_dir(root)
            .status()
            .unwrap()
            .success()
    );
    std::fs::create_dir_all(root.join("api")).unwrap();
    std::fs::write(root.join("api/buf.yaml"), "version: v2\n").unwrap();
    std::fs::write(
        root.join(".editorconfig"),
        "[*.sh]\nswitch_case_indent = true\n",
    )
    .unwrap();
    let tools: Vec<(&str, Option<String>)> = choices(root)
        .into_iter()
        .map(|c| (c.tool, c.config))
        .collect();
    assert_eq!(
        tools,
        [
            ("buf", Some("api/buf.yaml".to_string())),
            ("shfmt", Some(".editorconfig".to_string()))
        ]
    );
}
