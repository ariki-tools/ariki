//! Per-ticket feedback. Polling and sampling stay inside the scheduler.
//! Observations cannot grant launch authority or carry a reservation handle.

use super::{
    Admission,
    admission::Poll,
    status::{Reason, Wait},
};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Event {
    Queued { pos: i64 },
    Capacity { used: i64, limit: u32 },
    Cpu { idle: u8, min: u8 },
    Refresh,
    Reserved,
    ReservedDegraded,
    Gone,
    Reconcile,
}

impl Event {
    pub fn observe(poll: &Poll) -> Option<Self> {
        match *poll {
            Poll::Measure => None,
            Poll::Refresh => Some(Self::Refresh),
            Poll::Busy { idle, minimum } => Some(Self::Cpu { idle, min: minimum }),
            Poll::Degraded(_) => Some(Self::ReservedDegraded),
            Poll::Queue(ref result) => Some(Self::queue(result)),
        }
    }

    fn queue(result: &Admission) -> Self {
        match result {
            Admission::Reserved(_) => Self::Reserved,
            Admission::AlreadyReserved(_) => Self::Reconcile,
            Admission::Gone => Self::Gone,
            Admission::Waiting(wait) => Self::waiting(wait),
        }
    }

    fn waiting(wait: &Wait) -> Self {
        let used = wait.active;
        let limit = wait.limit.get();
        match wait.reason() {
            Reason::EarlierTickets => Self::Queued { pos: wait.position },
            Reason::Capacity => Self::Capacity { used, limit },
        }
    }

    fn is_progress(self) -> bool {
        matches!(
            self,
            Self::Queued { .. } | Self::Capacity { .. } | Self::Cpu { .. } | Self::Refresh
        )
    }
}

/// A single admission attempt ends on its first outcome. Optional progress
/// gives the initial reason only, even if later polls alternate reasons.
#[derive(Default, PartialEq)]
pub enum Feedback {
    WithProgress,
    #[default]
    OutcomeOnly,
    AdmissionReported,
}

impl Feedback {
    pub fn update(&mut self, poll: &Poll) -> Option<Event> {
        if *self == Self::AdmissionReported {
            return None;
        }
        let event = Event::observe(poll)?;
        if event.is_progress() {
            let emit = *self == Self::WithProgress;
            *self = Self::OutcomeOnly;
            return emit.then_some(event);
        }
        *self = Self::AdmissionReported;
        Some(event)
    }
}

pub fn terminal(event: Event) -> String {
    match event {
        Event::Queued { pos } => format!("Tests queued · #{pos}"),
        Event::Capacity { used, limit } => format!("Tests · {used} used · limit {limit}"),
        Event::Cpu { idle, min } => format!("Tests waiting · CPU idle {idle}% < {min}%"),
        Event::Refresh => "Tests waiting · resampling CPU".into(),
        Event::Reserved => "Test slot reserved".into(),
        Event::ReservedDegraded => "Test slot reserved · CPU unavailable".into(),
        Event::Gone => "Ticket unavailable · check job first".into(),
        Event::Reconcile => "Existing reservation · check job first".into(),
    }
}

#[path = "completion.rs"]
pub mod completion;

#[cfg(test)]
#[path = "feedback_test.rs"]
mod tests;
