use super::*;

#[test]
fn the_lockfile_picks_the_runner() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let none = if which("bun") { "bun" } else { "npm" };
    assert_eq!(runner(root), none);
    std::fs::write(root.join("package-lock.json"), "{}").unwrap();
    assert_eq!(script(root, "lint"), "npm run lint --silent");
    std::fs::write(root.join("yarn.lock"), "").unwrap();
    assert_eq!(script(root, "lint"), "yarn run lint");
    std::fs::write(root.join("pnpm-lock.yaml"), "").unwrap();
    assert_eq!(script(root, "test"), "pnpm run test");
    std::fs::write(root.join("bun.lock"), "").unwrap();
    assert_eq!(script(root, "test"), "bun run test");
}
