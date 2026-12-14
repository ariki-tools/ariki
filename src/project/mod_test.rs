use super::*;

fn write(root: &Path, name: &str, text: &str) {
    std::fs::write(root.join(name), text).unwrap();
}

#[test]
fn style_follows_the_project() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert_eq!(Style::detect(root), Style::default());
    assert!(Style::detect(root).report().is_none());
    write(root, "eslint.config.js", "export default []");
    write(root, "package.json", r#"{"prettier": {}}"#);
    let style = Style::detect(root);
    assert!(style.eslint && style.prettier && style.own_js());
    write(root, "biome.json", "{}");
    assert!(!Style::detect(root).own_js());
    write(root, "pyproject.toml", "[tool.black]\nline-length = 100\n");
    assert!(Style::detect(root).black_not_ruff());
    assert!(Style::detect(root).report().unwrap().contains("black"));
}

#[test]
fn lint_command_prefers_the_projects_own() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert_eq!(lint_command(root), "");
    write(root, "Cargo.toml", "[package]");
    assert_eq!(
        lint_command(root),
        "cargo clippy --all-targets -- -D warnings"
    );
    write(root, "Makefile", "lint: deps\n\tgolangci-lint run\n");
    assert_eq!(lint_command(root), "make lint");
    write(root, "package.json", r#"{"scripts":{"lint":"eslint ."}}"#);
    write(root, "package-lock.json", "{}");
    assert_eq!(lint_command(root), "npm run lint --silent");
    write(root, "justfile", "lint:\n  cargo clippy\n");
    assert_eq!(lint_command(root), "just lint");
}

#[test]
fn targets_need_a_colon_or_space() {
    assert!(has_target("lint:\n", "lint"));
    assert!(has_target("build:\nlint arg:\n", "lint"));
    assert!(!has_target("linter:\n", "lint"));
}

#[test]
fn hook_managers_are_found() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(hook_managers(root).is_empty());
    std::fs::create_dir(root.join(".husky")).unwrap();
    write(root, ".pre-commit-config.yaml", "repos: []");
    assert_eq!(hook_managers(root), ["husky", "pre-commit"]);
}

#[test]
fn an_editorconfig_with_shfmt_keys_chooses_shfmt() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, ".editorconfig", "[*]\nindent_size = 2\n");
    assert!(!Style::detect(root).shfmt);
    write(root, ".editorconfig", "[*.sh]\nSwitch_Case_Indent = true\n");
    assert!(Style::detect(root).shfmt && shfmt_editorconfig(root));
}
