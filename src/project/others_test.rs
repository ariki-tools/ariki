use super::*;

fn write(root: &Path, name: &str, text: &str) {
    let path = root.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn whole_words_only() {
    assert!(mentions("id: ruff-format", "ruff"));
    assert!(mentions("npx eslint --fix", "eslint"));
    assert!(!mentions("blacklist: true", "black"));
    assert!(!mentions("my_ruff", "ruff"));
}

#[test]
fn lefthook_section() {
    let text = "pre-push:\n  commands:\n    t:\n      run: eslint\npre-commit:\n  commands:\n    r:\n      run: ruff check\nother: x\n";
    let section = yaml_section(text, "pre-commit");
    assert!(section.contains("ruff") && !section.contains("eslint"));
}

#[test]
fn reads_every_manager() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(run_at_commit(root).is_empty());
    write(
        root,
        ".pre-commit-config.yaml",
        "repos:\n- repo: https://github.com/astral-sh/ruff-pre-commit\n  hooks:\n  - id: ruff\n# - id: black\n- repo: https://github.com/gitleaks/gitleaks\n  hooks:\n  - id: gitleaks\n",
    );
    write(root, ".husky/pre-commit", "npx lint-staged\n");
    write(
        root,
        "package.json",
        r#"{"lint-staged": {"*.ts": ["eslint --fix", "prettier --write"]}}"#,
    );
    let found: Vec<_> = run_at_commit(root).into_iter().collect();
    assert_eq!(
        found,
        ["eslint", "gitleaks", "prettier", "ruff", "ruff format"]
    );
}
