//! Retry cleanup without ever launching the job again.
use super::{Error, Job, Launch, Observation, Result, State};
use std::process::ExitStatus;

#[derive(Default)]
pub(super) struct Monitor {
    warned: bool,
    draining: bool,
    retries: u8,
}

type Outcome = Result<Option<ExitStatus>>;
type Report<'a> = &'a mut dyn FnMut(Observation);

impl Monitor {
    pub(super) fn step(&mut self, job: &mut Job<'_>, report: Report<'_>) -> Outcome {
        match job.poll() {
            Ok(state) => self.observe(state, report),
            Err(Launch::Storage) if self.retries < 3 => self.retry(),
            Err(_) => self.reconcile(job, report),
        }
    }

    fn retry(&mut self) -> Outcome {
        self.retries += 1;
        Ok(None)
    }

    fn reconcile(&mut self, job: &Job<'_>, report: Report<'_>) -> Outcome {
        self.warn(report);
        self.observe(job.completed().ok_or(Error::Supervision)?, report)
    }

    fn observe(&mut self, state: State, report: Report<'_>) -> Outcome {
        match state {
            State::Finished(status) => Ok(Some(status)),
            State::NotStarted(reason) => Err(super::launch_error(reason)),
            State::Uncertain => self.uncertain(report),
            State::Draining if !self.draining => self.drain(report),
            _ => Ok(None),
        }
    }

    fn drain(&mut self, report: Report<'_>) -> Outcome {
        self.draining = true;
        report(Observation::Draining {
            waiting_for_workers: true,
        });
        Ok(None)
    }

    fn uncertain(&mut self, report: Report<'_>) -> Outcome {
        self.warn(report);
        super::signals::interrupted()?;
        Ok(None)
    }

    fn warn(&mut self, report: Report<'_>) {
        if !self.warned {
            report(Observation::Uncertain { uncertain: 1 });
            self.warned = true;
        }
    }
}
