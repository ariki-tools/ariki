//! Keep wrapper output separate from test output. Only interactive waits
//! need a progress message. Typed observations stay in process.
use std::ffi::OsString;

#[derive(clap::Args)]
pub(crate) struct RunArgs {
    /// Share the local test queue across terminals and worktrees
    #[arg(long, value_parser = ["tests"], required = true)]
    resource: String,
    /// Executable followed by its literal arguments
    #[arg(last = true, required = true, num_args = 1.., value_name = "PROGRAM")]
    command: Vec<OsString>,
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn cmd_run(_: RunArgs) -> Result<u8, String> {
    Err("Test capacity requires macOS or Linux.".into())
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
use ariki::resources::{
    feedback::{self, Event},
    personal,
    runner::{self, Error, Observation},
};

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) fn cmd_run(args: RunArgs) -> Result<u8, String> {
    use std::os::unix::process::ExitStatusExt;
    let mut queue = personal::open()?;
    match runner::run(&mut queue, args.command, personal::policy, observe) {
        Ok(status) => match status.signal() {
            Some(signal) => Ok(propagate(signal)),
            None => Ok(status.code().unwrap_or(125) as u8),
        },
        Err(Error::Cancelled { signal }) => Ok(propagate(signal)),
        Err(error) => Ok(diagnostic(error)),
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn propagate(signal: i32) -> u8 {
    // SAFETY: cleanup has completed. Restore conventional shell semantics
    // by delivering the child's terminating signal to this wrapper only.
    unsafe {
        libc::signal(signal, libc::SIG_DFL);
        libc::raise(signal);
    }
    (128 + signal) as u8
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn observe(event: Observation) {
    use std::io::{IsTerminal, Write};
    let mut err = std::io::stderr();
    let message = match event {
        Observation::Draining { .. } => {
            "Waiting for workers. Ctrl-C exits the wrapper and keeps the slot until recovery."
                .into()
        }
        Observation::Uncertain { .. } => {
            "Cannot verify worker exit. Test capacity retained.".into()
        }
        Observation::Admission(Event::ReservedDegraded) => {
            "CPU unavailable. Test slot limit still applies.".into()
        }
        Observation::Admission(event) if err.is_terminal() => progress(event),
        _ => return,
    };
    if !message.is_empty() {
        let _ = writeln!(err, "ariki: {message}");
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn progress(event: Event) -> String {
    match event {
        Event::Reserved | Event::Gone | Event::Reconcile => String::new(),
        _ => format!("{} · Ctrl-C to cancel", feedback::terminal(event)),
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn diagnostic(error: Error) -> u8 {
    use std::io::Write;
    let (code, message) = match error {
        Error::GroupConflict => (
            125,
            "This process group already holds a test slot. Check the parent job.",
        ),
        Error::Policy => (
            125,
            "Check the personal resources.tests policy in resources.toml.",
        ),
        Error::Expired => (
            125,
            "Wait deadline or heartbeat expired. Tests did not start.",
        ),
        Error::Missing => (127, "Test executable or interpreter not found."),
        Error::CannotExecute => (126, "Cannot execute the test program."),
        Error::Unavailable => (125, "Cannot verify the local clock or process identity."),
        Error::Queue => (
            125,
            "Test queue unavailable. Check local storage before retrying.",
        ),
        _ => (125, "Job state uncertain. Inspect workers before retrying."),
    };
    let _ = writeln!(std::io::stderr(), "ariki: {message}");
    code
}
