//! Run only the Homebrew installation that owns the running Ariki binary.
use super::Tool;
use super::process::execute;
use std::io;
use std::path::{Path, PathBuf};

impl Tool {
    fn package(self) -> (&'static str, &'static str) {
        match self {
            Self::Ariki => ("ariki-tools/tap/ariki", "ariki"),
            Self::Kimun => ("lnds/kimun/kimun", "km"),
            Self::Gitleaks => ("gitleaks", "gitleaks"),
            Self::AstGrep => ("ast-grep", "ast-grep"),
            Self::Just => ("just", "just"),
        }
    }
}

pub(super) fn bin_dir() -> io::Result<PathBuf> {
    let exe = std::env::current_exe()?.canonicalize()?;
    ["/opt/homebrew", "/usr/local", "/home/linuxbrew/.linuxbrew"]
        .map(Path::new)
        .into_iter()
        .filter(|p| exe.starts_with(p.join("Cellar/ariki")))
        .map(|p| p.join("bin"))
        .find(|bin| {
            bin.join("ariki")
                .canonicalize()
                .is_ok_and(|path| path == exe)
        })
        .ok_or_else(|| io::Error::other("requires Homebrew-managed Ariki"))
}

fn packages(tools: &[Tool]) -> io::Result<std::collections::BTreeSet<&'static str>> {
    if tools.is_empty() {
        return Err(io::Error::other("select at least one tool"));
    }
    Ok(tools.iter().map(|tool| tool.package().0).collect())
}

pub(super) fn upgrade(dir: &Path) -> io::Result<()> {
    let Ok(bin) = bin_dir() else { return Ok(()) };
    super::update(dir, |tools| run_in(&bin, tools))
}

fn run_in(bin: &Path, tools: &[Tool]) -> io::Result<()> {
    let selection = packages(tools)?;
    for package in &selection {
        let check = ["list", "--formula", "--versions", package];
        execute(bin, "brew", &check, 60)?;
    }
    execute(bin, "brew", &["update"], 300)?;
    let mut args = vec!["upgrade", "--formula"];
    args.extend(selection);
    execute(bin, "brew", &args, 1800)?;
    for tool in tools {
        let (_, name) = tool.package();
        let flag = crate::setup::version_flag(name);
        execute(bin, name, &[flag], 10)?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "brew_test.rs"]
mod tests;
