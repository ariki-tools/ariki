//! One CLI invocation. No other thread may reap children, handle job control
//! or start processes in this wrapper. Observers receive only typed data.
use super::{
    Queue, Reservation,
    clock::Clock,
    feedback::{
        Event, Feedback,
        completion::{Completion, Failure},
    },
    policy::Policy,
    signals,
    supervisor::{Failure as Launch, Job, State},
};
use std::{
    ffi::OsString,
    process::ExitStatus,
    time::{Duration, Instant},
};

#[path = "waiting.rs"]
mod waiting;

#[derive(Debug, PartialEq, serde::Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Error {
    GroupConflict,
    Unavailable,
    Policy,
    Queue,
    Expired,
    Cancelled { signal: i32 },
    Missing,
    CannotExecute,
    Supervision,
}

#[derive(Debug, serde::Serialize)]
#[serde(untagged)]
pub enum Observation {
    Admission(Event),
    Completion(Completion),
    Uncertain { uncertain: usize },
    Timing(Timing),
    Draining { waiting_for_workers: bool },
}

#[derive(Debug, Default, serde::Serialize)]
pub struct Timing {
    pub wait_ms: u128,
    pub sample_ms: u128,
    pub job_ms: u128,
    pub total_ms: u128,
    pub coordination_ms: u128,
    pub depth: i64,
    pub active: i64,
}

type Result<T> = std::result::Result<T, Error>;

struct Attempt<'a> {
    clock: Clock,
    feedback: Feedback,
    timing: Timing,
    report: &'a mut dyn FnMut(Observation),
}

pub fn run(
    queue: &mut Queue,
    args: Vec<OsString>,
    policy: impl FnMut() -> std::result::Result<Policy, &'static str>,
    mut report: impl FnMut(Observation),
) -> Result<ExitStatus> {
    let start = Instant::now();
    let _guard = signals::Guard::install().ok_or(Error::Unavailable)?;
    let mut attempt = Attempt {
        clock: Clock::open().ok_or(Error::Unavailable)?,
        feedback: Feedback::WithProgress,
        timing: Timing::default(),
        report: &mut report,
    };
    let result = attempt
        .wait(queue, policy)
        .and_then(|slot| attempt.execute(queue, slot, args));
    attempt.finish(start, &result);
    result
}

impl Attempt<'_> {
    fn execute(
        &mut self,
        queue: &mut Queue,
        slot: Reservation,
        args: Vec<OsString>,
    ) -> Result<ExitStatus> {
        let start = Instant::now();
        let mut job = Job::command(queue, slot, args);
        let result = self.supervise(&mut job);
        self.timing.job_ms = start.elapsed().as_millis();
        result
    }

    fn supervise(&mut self, job: &mut Job<'_>) -> Result<ExitStatus> {
        let mut monitor = Monitor::default();
        loop {
            if let Some(status) = monitor.step(job, self.report)? {
                return Ok(status);
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn finish(mut self, start: Instant, result: &Result<ExitStatus>) {
        let time = &mut self.timing;
        time.total_ms = start.elapsed().as_millis();
        time.coordination_ms = time
            .total_ms
            .saturating_sub(time.wait_ms + time.sample_ms + time.job_ms);
        (self.report)(Observation::Timing(self.timing));
        let result = result.as_ref().copied().map_err(|error| match error {
            Error::Missing | Error::CannotExecute => Failure::Launch,
            Error::Supervision => Failure::Supervision,
            _ => Failure::Queue,
        });
        (self.report)(Observation::Completion(self.feedback.finish(result)));
    }
}

#[path = "monitor.rs"]
mod monitor;
use monitor::Monitor;

fn launch_error(reason: Launch) -> Error {
    match reason {
        Launch::Missing => Error::Missing,
        Launch::Spawn => Error::CannotExecute,
        Launch::Cancelled(signal) => Error::Cancelled { signal },
        _ => Error::Supervision,
    }
}

impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Self::Queue
    }
}
