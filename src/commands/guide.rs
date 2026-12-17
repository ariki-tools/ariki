use super::{load, root};
use ariki::util::{git_output, has_head, which};

fn next_step(staged: bool, working: bool, committed: bool) -> &'static str {
    match (staged, working, committed) {
        (true, true, _) => {
            "You have changes both inside and outside the next commit. Review git diff and git diff --cached first. Some linters read the working copy."
        }
        (true, false, _) => {
            "Run ariki check --stage to review what you prepared for the next commit."
        }
        (false, true, _) => {
            "Run ariki check to review your changes. Fix the first problem it reports, then run it again."
        }
        (false, false, false) => {
            "Create a project file, then run ariki check to review your first change."
        }
        (false, false, true) => {
            "Your working tree is clean. In a project you trust, run ariki ci to check the last commit and run project commands."
        }
    }
}

fn changes(text: &str) -> Result<(bool, bool), String> {
    let mut staged = false;
    let mut working = false;
    for line in text.lines() {
        match line.as_bytes() {
            [b'1' | b'2', b' ', x, y, ..] => {
                staged |= *x != b'.';
                working |= *y != b'.';
            }
            [b'?', b' ', ..] => working = true,
            _ => {
                return Err("Unexpected Git status. Run git status to review your changes.".into());
            }
        }
    }
    Ok((staged, working))
}

fn advice(root: &std::path::Path) -> Result<&'static str, String> {
    let status = git_output(
        &["--no-optional-locks", "status", "--porcelain=v2"],
        root,
        None,
        30,
    );
    if !status.ok() {
        return Err("Cannot inspect this project. Run git status to diagnose the problem.".into());
    }
    if status.text.lines().any(|line| line.starts_with("u ")) {
        return Ok("Resolve the conflicts listed by git status before checking your changes.");
    }
    let (staged, working) = changes(&status.text)?;
    Ok(next_step(staged, working, has_head(root)))
}

pub(crate) fn cmd_guide() -> Result<u8, String> {
    if !which("git") {
        return Err("Install Git, then run ariki guide in your project folder.".into());
    }
    let Ok(root) = root() else {
        println!(
            "Open your project folder in a terminal. If it is a new project, run git init there. Then run ariki guide again."
        );
        return Ok(0);
    };
    let cfg = load(&root)?;
    println!("{}", advice(&root)?);
    setup_hints(&root);
    if let Some(scanner) = cfg.checks.required_sast {
        println!(
            "This project requires {} on push and in CI. Run ariki push-check in a clean, trusted checkout to test it.",
            scanner.name()
        );
    }
    Ok(0)
}

fn setup_hints(root: &std::path::Path) {
    if !root.join(".ariki.toml").exists() {
        println!(
            "You can start without setup. Run ariki init only when you want to add configuration and automatic hooks."
        );
    }
    if !which("km") {
        println!(
            "Install kimün (km) for code health feedback. Run ariki doctor to see available tools."
        );
    }
}
