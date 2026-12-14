use super::*;

#[test]
fn reads_the_tools_section_only() {
    let dir = tempfile::tempdir().unwrap();
    let text = "[tools]\ngo = \"1.27\"\n\"github:sbdchd/squawk\" = \"2.75.0\"\n# typos = \"1\"\n\n[env]\nzizmor = \"x\"\n";
    std::fs::write(dir.path().join("mise.toml"), text).unwrap();
    let keys: Vec<String> = tools(dir.path()).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["go", "github:sbdchd/squawk"]);
}

#[test]
fn reads_tool_versions() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(".tool-versions"), "ruff 0.9.1\nnodejs 24\n").unwrap();
    let keys: Vec<String> = tools(dir.path()).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ["ruff", "nodejs"]);
}
