use super::*;

#[test]
fn reads_recipe_names() {
    let text = "set shell := [\"bash\"]\nversion := \"1\"\n\ndefault:\n    @just --list\n\n# runs tests\ntest *args:\n    cargo test {{args}}\n@lint: fmt\n    cargo clippy\n[private]\nhelper:\n    echo\n";
    assert_eq!(recipes(text), ["default", "test", "lint", "helper"]);
}

#[test]
fn ecosystems() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert!(detect(root).is_empty());
    std::fs::create_dir(root.join("bin")).unwrap();
    std::fs::write(root.join("bin/rails"), "").unwrap();
    assert_eq!(detect(root)[0], ("test", "bin/rails test".to_string()));
    let rails = generate(root);
    assert!(rails.contains("test:\n    bin/rails test") && rails.contains("ci:\n    ariki ci"));
}

#[test]
fn node_uses_its_scripts() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(
        root.join("package.json"),
        r#"{"scripts":{"test":"vitest","dev":"vite"}}"#,
    )
    .unwrap();
    std::fs::write(root.join("package-lock.json"), "{}").unwrap();
    let tasks = detect(root);
    assert_eq!(
        tasks,
        [
            ("test", "npm run test".into()),
            ("dev", "npm run dev".into())
        ]
    );
}

#[test]
fn recipe_command_needs_the_recipe() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    assert_eq!(recipe_command(root, "test"), None);
    std::fs::write(root.join("justfile"), "test:\n    cargo test\n").unwrap();
    assert_eq!(recipe_command(root, "test").as_deref(), Some("just test"));
    assert_eq!(recipe_command(root, "lint"), None);
}
