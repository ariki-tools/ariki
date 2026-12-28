//! Only the supervisor can confirm a job outcome. The final observation
//! consumes the feedback state and never goes through progress suppression.

use super::Feedback;
use serde::Serialize;
use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Failure {
    Queue,
    Launch,
    Supervision,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[must_use]
pub enum Completion {
    Exited { code: i32 },
    Signaled { signal: i32 },
    SupervisorError { reason: Failure },
}

impl Feedback {
    pub fn finish(self, result: Result<ExitStatus, Failure>) -> Completion {
        match result {
            Ok(status) => child(status),
            Err(reason) => Completion::SupervisorError { reason },
        }
    }
}

fn child(status: ExitStatus) -> Completion {
    if let Some(code) = status.code() {
        return Completion::Exited { code };
    }
    match status.signal() {
        Some(signal) => Completion::Signaled { signal },
        None => Completion::SupervisorError {
            reason: Failure::Supervision,
        },
    }
}
