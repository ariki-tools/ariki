//! Package maintenance runs away from the checkout with a minimal environment.
use crate::util::home;
use std::io;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

fn command(bin: &Path, program: &str) -> Command {
    let mut cmd = Command::new(bin.join(program));
    Command::env_clear(&mut cmd);
    let path = format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display());
    Command::env(&mut cmd, "HOME", home());
    Command::env(&mut cmd, "PATH", path);
    Command::env(&mut cmd, "GIT_TERMINAL_PROMPT", "0");
    Command::env(&mut cmd, "HOMEBREW_NO_INSTALL_CLEANUP", "1");
    cmd.process_group(0)
        .current_dir(home())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd
}

pub(super) fn execute(bin: &Path, program: &str, args: &[&str], seconds: u64) -> io::Result<()> {
    let mut child = command(bin, program).args(args).spawn()?;
    match crate::policy::wait_group(&mut child, Duration::from_secs(seconds)) {
        Ok(0) => Ok(()),
        _ => Err(io::Error::other(format!(
            "{program} {} failed or timed out",
            args[0]
        ))),
    }
}
