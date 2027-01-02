//! Configuration. The defaults are the template `templates/ariki.toml` itself; a
//! repository's `.ariki.toml` is merged over them, key by key. Unknown keys are errors,
//! so a typo never silently turns a gate off.

mod diagnostics;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;
use toml::Table;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Attribution {
    Omit,
    Client,
    Preserve,
}

const DEFAULTS: &str = include_str!("../templates/ariki.toml");

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub gate: Gate,
    pub hooks: Hooks,
    pub guard: Guard,
    pub commit: Commit,
    pub checks: Checks,
    pub review: Review,
    pub worktree: Worktree,
    pub ci: Ci,
    pub index: Index,
    pub telemetry: Telemetry,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub enum ProgressiveLinter {
    #[serde(rename = "rubocop")]
    Rubocop,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Gate {
    pub progressive_lint: Vec<ProgressiveLinter>,
    pub commit_tolerance: f64,
    pub push_tolerance: f64,
    pub push_scope: String,
    pub fail_below: String,
    pub max_dup_ratio: f64,
    pub progressive_duplication: bool,
    pub progressive_score: bool,
    pub progressive_complexity: bool,
    pub progressive_maintainability_min: Option<f64>,
    pub infra_fail_on: Vec<String>,
    pub context_max_tokens: u32,
    pub cognitive_max: u32,
    pub dead_doc_refs: bool,
    pub stale_docs: bool,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Hooks {
    pub post_edit: bool,
    pub format: bool,
    pub stop_gate: bool,
    pub session_context: bool,
    pub max_feedback_lines: usize,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Guard {
    pub block_no_verify: bool,
    pub block_force_push: bool,
    pub protected_branches: Vec<String>,
    pub block_push_to_protected: bool,
    pub ask_destructive: bool,
    pub ask_secrets: bool,
    pub extra_deny: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    pub agent_attribution: Attribution,
    pub conventional: bool,
    pub signoff: bool,
    pub types: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    pub linters: bool,
    pub agent_rules: bool,
    pub profiles: bool,
    pub security: bool,
    pub required_sast: Option<Scanner>,
    pub graph: bool,
    pub skip_duplicates: bool,
    pub secrets: bool,
    pub lint: String,
    pub test: String,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Scanner {
    Semgrep,
    Opengrep,
}

impl Scanner {
    pub fn name(self) -> &'static str {
        match self {
            Self::Semgrep => "semgrep",
            Self::Opengrep => "opengrep",
        }
    }
}

#[derive(Debug, Deserialize, Clone, Default)]
#[serde(deny_unknown_fields, default)]
pub struct Models {
    pub fast: String,
    pub deep: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub mode: String,
    pub agents: Vec<String>,
    pub risk_fast: u32,
    pub risk_deep: u32,
    pub block_on: String,
    pub timeout: u64,
    pub max_diff_chars: usize,
    pub sensitive_paths: Vec<String>,
    pub models: BTreeMap<String, Models>,
}

impl Review {
    /// The model an agent uses for a fast or a deep review ("" lets the CLI choose).
    pub fn model(&self, agent: &str, deep: bool) -> String {
        let models = self.models.get(agent).cloned().unwrap_or_default();
        if deep { models.deep } else { models.fast }
    }
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Worktree {
    pub dir: String,
    pub base: String,
    pub sync_on_start: bool,
    pub protect_base: bool,
    pub update: String,
    pub regenerable: Vec<String>,
    pub also_regenerable: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Ci {
    pub steps: Vec<String>,
    pub status_context: String,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Index {
    pub tools: Vec<String>,
}

#[derive(Debug, Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Telemetry {
    pub enabled: bool,
}

/// Merge `over` into `base`, descending into tables so partial sections keep the rest.
fn merge(base: &mut Table, over: Table) {
    for (key, value) in over {
        match (base.get_mut(&key), value) {
            (Some(toml::Value::Table(inner)), toml::Value::Table(value)) => merge(inner, value),
            (_, value) => {
                base.insert(key, value);
            }
        }
    }
}

impl Gate {
    pub(crate) fn progressive_health(&self) -> bool {
        self.progressive_score
            || self.progressive_complexity
            || self.progressive_maintainability_min.is_some()
    }
}

pub(crate) fn parse(user: &str) -> Result<Config, String> {
    let mut table: Table = DEFAULTS
        .parse()
        .map_err(|e| format!("built-in defaults: {e}"))?;
    merge(&mut table, diagnostics::settings(user)?);
    let cfg = Config::deserialize(table).map_err(diagnostics::setting_error)?;
    if !(0.0..=100.0).contains(&cfg.gate.max_dup_ratio) {
        return Err(".ariki.toml: max_dup_ratio must be between 0 and 100".into());
    }
    if cfg
        .gate
        .progressive_maintainability_min
        .is_some_and(|v| !(0.0..=100.0).contains(&v))
    {
        return Err(
            ".ariki.toml: progressive_maintainability_min must be between 0 and 100".into(),
        );
    }
    if !cfg.checks.security && cfg.checks.required_sast.is_some() {
        return Err(".ariki.toml: required_sast needs checks.security = true".into());
    }
    Ok(cfg)
}

impl Default for Config {
    fn default() -> Self {
        parse("").expect("the built-in template is a valid configuration")
    }
}

/// Defaults, overridden by `<root>/.ariki.toml` when present.
pub fn load(root: Option<&Path>) -> Result<Config, String> {
    let file = root.map(|r| r.join(".ariki.toml")).filter(|p| p.is_file());
    let user = file
        .map(std::fs::read_to_string)
        .transpose()
        .map_err(|e| format!(".ariki.toml: {e}"))?;
    parse(&user.unwrap_or_default())
}

#[cfg(test)]
#[path = "config_test.rs"]
mod tests;
