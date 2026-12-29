//! ariki keeps code quality at its best while agents write it: tiered quality gates,
//! guardrails and observability for coding agents and git, built from existing tools.
//!
//! # The name
//!
//! *Ariki* is the Rapa Nui word for chief: the hereditary leaders of Rapa Nui (Easter Island),
//! whose first *ariki mau*, supreme chief, was Hotu Matu'a in the island's tradition. The word
//! is shared across Polynesia: *ariki* in Māori, *aliʻi* in Hawaiian, *ariʻi* in Tahitian. A
//! chief does not do every task; it keeps the whole crew working well, which is this crate's
//! job with coding agents. The mark is a moai, the stone face of an ancestor who watches over
//! the community from an *ahu*, the stone platform, wearing a red *pukao*, the topknot of
//! chiefs, carved from the scoria of Puna Pau. In the site's picture the stones of the ahu are
//! the tiers of feedback. They are the heritage of the Rapa Nui people, used with respect.

pub mod adapters;
pub mod briefing;
pub mod checks;
pub mod ci;
pub mod config;
pub mod gates;
pub mod graph;
pub mod guard;
pub mod hooks;
pub mod index;
pub mod install;
pub mod policy;
pub mod project;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod resources;
pub mod review;
pub mod session;
pub mod setup;
pub mod statusline;
mod stop;
pub mod telemetry;
pub mod updates;
pub mod util;
pub mod wiring;
pub mod worktree;
