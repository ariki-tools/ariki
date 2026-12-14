//! Which runner a JavaScript project's scripts go through. The project's lockfile decides;
//! with none, bun is preferred over npm when it is installed.

use crate::util::which;
use std::path::Path;

/// Lockfiles and the runner each one means, in order of preference.
const LOCKFILES: [(&str, &str); 5] = [
    ("bun.lock", "bun"),
    ("bun.lockb", "bun"),
    ("pnpm-lock.yaml", "pnpm"),
    ("yarn.lock", "yarn"),
    ("package-lock.json", "npm"),
];

/// The runner the project chose, or bun when it chose none and bun is here.
pub fn runner(root: &Path) -> &'static str {
    let chosen = LOCKFILES.iter().find(|(file, _)| root.join(file).exists());
    match chosen {
        Some((_, runner)) => runner,
        None if which("bun") => "bun",
        None => "npm",
    }
}

/// The command that runs `script` from package.json.
pub fn script(root: &Path, script: &str) -> String {
    match runner(root) {
        "npm" => format!("npm run {script} --silent"),
        runner => format!("{runner} run {script}"),
    }
}

#[cfg(test)]
#[path = "js_test.rs"]
mod tests;
