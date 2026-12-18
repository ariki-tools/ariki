//! Command-line preferences and status.
use super::{Mode, Policy, RESULT, Tool, brew, directory, read, save, update};
use clap::Args;
use std::{fs, io};

#[derive(Args)]
pub struct Options {
    /// Omit the mode to see current settings and the last result
    #[arg(value_enum)]
    mode: Option<Mode>,
    /// Comma-separated Homebrew tools (defaults to ariki,kimun)
    #[arg(long, value_delimiter = ',', requires = "mode")]
    tools: Vec<Tool>,
    #[arg(long, hide = true, conflicts_with = "mode")]
    due: bool,
}

impl Options {
    fn policy(self, mode: Mode) -> Policy {
        let tools = match self.tools.as_slice() {
            [] => vec![Tool::Ariki, Tool::Kimun],
            _ => self.tools,
        };
        Policy { mode, tools }
    }

    pub fn apply(self) -> io::Result<()> {
        let dir = directory()?;
        if self.due {
            return update(&dir, brew::upgrade);
        }
        if let Some(mode) = self.mode {
            save(&dir, &self.policy(mode))?;
        }
        let settings = toml::to_string(&read(&dir)?).map_err(io::Error::other)?;
        let last = fs::read_to_string(dir.join(RESULT)).unwrap_or_else(|_| "no attempts".into());
        println!("{settings}Last Homebrew update: {last}");
        Ok(())
    }
}
