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

#[test]
fn reads_the_version_however_it_is_written() {
    let pairs = [
        ("trivy = \"0.69.4\" # pinned", "0.69.4"),
        (
            "trivy = { version = \"0.69.5\", os = [\"linux\"] }",
            "0.69.5",
        ),
        ("\"aqua:aquasecurity/trivy\" = \"0.77.0\"", "0.77.0"),
        ("trivy 0.69.6 0.70.0", "0.69.6"),
    ];
    for (line, version) in pairs {
        assert_eq!(name(line).unwrap().1, version, "{line}");
    }
}
