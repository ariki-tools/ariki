use super::{
    Task,
    state::{Snapshot, State},
};
use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Action {
    OpenProject,
    ResolveConflicts,
    FirstChange,
    Check,
    CheckStage,
    ReviewDiff,
    Ci,
    CompareReport,
    CheckoutStats,
    InspectHooks,
    ImpactHead,
    ImpactBase,
}

pub(super) fn recommend(task: Task, snapshot: &Snapshot) -> Action {
    use Action::*;
    match (task, snapshot.state) {
        (_, State::Outside) => OpenProject,
        (_, State::Conflict) => ResolveConflicts,
        (Task::History, _) => CheckoutStats,
        (Task::Hooks, _) => InspectHooks,
        (Task::Resume, State::Clean) => CompareReport,
        (Task::Impact, State::Clean) => ImpactBase,
        (_, State::Mixed) => ReviewDiff,
        (Task::Impact, _) if snapshot.tracked_diff => ImpactHead,
        (_, State::Working) => Check,
        (_, State::Staged) => CheckStage,
        (_, State::Empty) => FirstChange,
        (_, State::Clean) => Ci,
    }
}
