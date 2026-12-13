//! ariki keeps code quality at its best while agents write it: tiered quality gates,
//! guardrails and observability for coding agents and git, built from existing tools.

pub mod adapters;
pub mod briefing;
pub mod checks;
pub mod ci;
pub mod config;
pub mod gates;
pub mod guard;
pub mod hooks;
pub mod install;
pub mod project;
pub mod review;
pub mod session;
pub mod setup;
pub mod statusline;
pub mod telemetry;
pub mod util;
pub mod wiring;
pub mod worktree;
