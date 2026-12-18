use super::catalog::linter_for;
use super::*;

#[test]
fn linters_follow_languages() {
    assert_eq!(linter_for("Python").map(|t| t.bin), Some("ruff"));
    assert_eq!(linter_for("TypeScript").map(|t| t.bin), Some("biome"));
    assert!(linter_for("Markdown").is_none());
}

#[test]
fn required_tools_come_first() {
    let tools = wanted(None);
    assert_eq!(tools[0].bin, "git");
    assert_eq!(tools[1].bin, "km");
    assert!(tools[0].why.starts_with("required"));
}

#[test]
fn reads_git_version() {
    assert!(version("git", "--version").is_some_and(|v| v >= (2, 0)));
    assert!(version("no-such-tool-ariki", "--version").is_none());
}
