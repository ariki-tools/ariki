//! The files a repository starts with: `.ariki.toml`, `.kimun.toml`, AGENTS.md, CI.
//! Each one is written only when missing; what the project already has is reported and kept.

use crate::project::{self, Style};
use crate::util::{run, which};
use crate::wiring::load_json;
use std::io;
use std::path::Path;

const TEST_COMMANDS: [(&str, &str); 8] = [
    ("Cargo.toml", "cargo test --quiet"),
    ("go.mod", "go test ./..."),
    ("pyproject.toml", "python3 -m pytest -q"),
    ("pytest.ini", "python3 -m pytest -q"),
    ("mix.exs", "mix test"),
    ("pubspec.yaml", "dart test"),
    ("bin/rails", "bin/rails test"),
    ("Gemfile", "bundle exec rake test"),
];

fn node_test(root: &Path) -> Option<String> {
    load_json(&root.join("package.json"))["scripts"]["test"].as_str()?;
    let bun = root.join("bun.lock").exists() || root.join("bun.lockb").exists();
    Some(
        (if bun {
            "bun run test"
        } else {
            "npm test --silent"
        })
        .into(),
    )
}

/// The project's test command, guessed from its manifests.
pub fn detect_test_command(root: &Path) -> String {
    let by_marker = || {
        TEST_COMMANDS
            .iter()
            .find(|(m, _)| root.join(m).is_file())
            .map(|(_, c)| c.to_string())
    };
    project::just::recipe_command(root, "test")
        .or_else(|| node_test(root))
        .or_else(by_marker)
        .unwrap_or_default()
}

fn ariki_toml(root: &Path) -> io::Result<Option<String>> {
    let target = root.join(".ariki.toml");
    if target.exists() {
        return Ok(Some("kept your .ariki.toml".into()));
    }
    let (test, lint) = (detect_test_command(root), project::lint_command(root));
    let text = include_str!("../../templates/ariki.toml")
        .replace("test = \"\"", &format!("test = \"{test}\""))
        .replace("lint = \"\"", &format!("lint = \"{lint}\""));
    std::fs::write(&target, text)?;
    let shown = |c: &str| {
        if c.is_empty() {
            "none detected".to_string()
        } else {
            c.to_string()
        }
    };
    Ok(Some(format!(
        "wrote .ariki.toml (lint: {}; test: {})",
        shown(&lint),
        shown(&test)
    )))
}

/// Hook managers and style tools the project already uses: kept, and said so.
fn existing(root: &Path) -> Vec<String> {
    let managers = project::hook_managers(root);
    let twice: Vec<&str> = project::run_at_commit(root).into_iter().collect();
    let skipped = if twice.is_empty() {
        String::new()
    } else {
        format!(
            "; at commit ariki skips what they already run: {}",
            twice.join(", ")
        )
    };
    let hooks = (!managers.is_empty()).then(|| {
        format!(
            "git: {} kept; ariki's named hooks run next to it{skipped}",
            managers.join(", ")
        )
    });
    hooks
        .into_iter()
        .chain(Style::detect(root).report())
        .collect()
}

fn kimun_toml(root: &Path) -> Option<&'static str> {
    if root.join(".kimun.toml").exists() {
        return Some("kept your .kimun.toml");
    }
    if !which("km") {
        return None;
    }
    let ok = run(&["km", "init", "--yes"], root, 120).ok();
    Some(if ok {
        "wrote .kimun.toml (km init, calibrated to this code)"
    } else {
        "km init failed; run it yourself"
    })
}

pub(super) fn config(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    log.extend(existing(root));
    log.push(super::tasks::justfile(root)?);
    log.extend(ariki_toml(root)?);
    log.extend(kimun_toml(root).map(String::from));
    Ok(())
}

/// AGENTS.md is the one source; CLAUDE.md imports it.
pub(super) fn context(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let (agents, claude) = (root.join("AGENTS.md"), root.join("CLAUDE.md"));
    match (agents.exists(), claude.exists()) {
        (false, false) => {
            std::fs::write(&agents, include_str!("../../templates/AGENTS.md"))?;
            std::fs::write(&claude, "@AGENTS.md\n")?;
            log.push(
                "wrote AGENTS.md (fill in the blanks; keep it short) and CLAUDE.md → @AGENTS.md"
                    .into(),
            );
        }
        (true, false) => {
            std::fs::write(&claude, "@AGENTS.md\n")?;
            log.push("wrote CLAUDE.md → @AGENTS.md (one source of truth)".into());
        }
        (false, true) => log.push(
            "CLAUDE.md without AGENTS.md: move it to AGENTS.md and import it from CLAUDE.md".into(),
        ),
        (true, true) => {}
    }
    Ok(())
}

pub(super) fn ci(root: &Path, log: &mut Vec<String>) -> io::Result<()> {
    let target = root.join(".github/workflows/ariki.yml");
    if target.exists() {
        log.push("ci: .github/workflows/ariki.yml exists, left alone".into());
        return Ok(());
    }
    std::fs::create_dir_all(root.join(".github/workflows"))?;
    std::fs::write(&target, include_str!("../../templates/ci.yml"))?;
    log.push("ci: wrote .github/workflows/ariki.yml (the push tier on every pull request)".into());
    Ok(())
}

#[cfg(test)]
#[path = "scaffold_test.rs"]
mod tests;
