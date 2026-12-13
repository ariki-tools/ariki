use super::*;

#[test]
fn kinds() {
    assert_eq!(file_kind("src/a.py"), "py");
    assert_eq!(file_kind("docker/Dockerfile.dev"), "Dockerfile");
    assert_eq!(file_kind(".github/workflows/ci.yml"), "workflow");
    assert_eq!(file_kind("config/app.yml"), "yml");
}

#[test]
fn every_kind_has_its_linter() {
    for (kind, tool) in [
        ("py", "ruff"),
        ("tsx", "biome"),
        ("sh", "shellcheck"),
        ("rb", "rubocop"),
        ("workflow", "actionlint"),
    ] {
        assert_eq!(linters(kind)[0].0, tool);
    }
    assert!(linters("md").is_empty());
}
