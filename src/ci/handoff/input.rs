//! Accept only a projection of schema 1. No imported field becomes a command or Git ref.
use serde::Deserialize;
use std::io::{IsTerminal, Read};

const LIMIT: u64 = 256 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Evidence {
    schema_version: u8,
    pub head: String,
    pub base: String,
    pub status: Status,
    pub steps: Vec<Step>,
    pub skipped: Vec<serde::de::IgnoredAny>,
    // A diagnostic row cannot certify or override the reported steps.
    #[serde(default, rename = "health_checks")]
    _health_checks: Vec<serde::de::IgnoredAny>,
    #[serde(default, rename = "policy")]
    _policy: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Status {
    Passed,
    Failed,
    Incomplete,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Step {
    #[serde(rename = "name")]
    _name: String,
    status: Outcome,
    pub cached: bool,
    #[serde(rename = "seconds")]
    _seconds: f64,
    #[serde(rename = "tool")]
    _tool: Option<String>,
}

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Passed,
    Unavailable,
    Failed,
}

fn object_id(id: &str) -> bool {
    matches!(id.len(), 40 | 64)
        && id.bytes().any(|b| b != b'0')
        && id.bytes().all(|b| b.is_ascii_hexdigit())
}

impl Evidence {
    fn valid(&self) -> bool {
        self.schema_version == 1
            && object_id(&self.head)
            && object_id(&self.base)
            && self.head.len() == self.base.len()
            && !self.steps.is_empty()
    }

    pub fn outcome(&self) -> &'static str {
        let has = |status| self.steps.iter().any(|step| step.status == status);
        match self.status {
            Status::Failed => "failed",
            Status::Incomplete => "incomplete",
            Status::Passed if has(Outcome::Failed) || has(Outcome::Unavailable) => "inconsistent",
            Status::Passed => "passed",
        }
    }
}

pub(super) fn read() -> Option<Evidence> {
    let input = std::io::stdin();
    if input.is_terminal() {
        return None;
    }
    let mut bytes = vec![];
    input.lock().take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() > LIMIT as usize {
        return None;
    }
    serde_json::from_slice::<Evidence>(&bytes)
        .ok()
        .filter(Evidence::valid)
}
