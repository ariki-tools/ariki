//! Translate supervision states into one terminal outcome per run.
use super::{Error, Launch, Observation, Result, State};
use std::process::ExitStatus;

fn launch_error(reason: Launch) -> Error {
    match reason {
        Launch::Missing => Error::Missing,
        Launch::Spawn => Error::CannotExecute,
        Launch::Cancelled(signal) => Error::Cancelled { signal },
        _ => Error::Supervision,
    }
}

#[derive(Default)]
pub(super) struct Monitor {
    warned: bool,
    retries: u8,
}

impl Monitor {
    pub(super) fn step(
        &mut self,
        state: std::result::Result<State, Launch>,
        report: &mut dyn FnMut(Observation),
    ) -> Result<Option<ExitStatus>> {
        match state {
            Ok(State::Finished(status)) => return Ok(Some(status)),
            Ok(State::NotStarted(reason)) => return Err(launch_error(reason)),
            Ok(State::Uncertain) => self.warn(report),
            Err(Launch::Storage) if self.retries < 3 => self.retries += 1,
            Err(_) => return Err(Error::Supervision),
            _ => (),
        }
        Ok(None)
    }

    fn warn(&mut self, report: &mut dyn FnMut(Observation)) {
        if !self.warned {
            report(Observation::Uncertain { uncertain: 1 });
            self.warned = true;
        }
    }
}
