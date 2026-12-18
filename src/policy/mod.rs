//! Explicit, operator-provisioned checks against a committed range.
mod process;
pub(crate) use process::wait as wait_group;
mod runner;

use serde::{Deserialize, Serialize};
mod bundle;
use bundle::{load, verify};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Policy {
    schema: u8,
    checks: Vec<Check>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Check {
    id: String,
    provider: Provider,
    executable: PathBuf,
    sha256: String,
    timeout_seconds: u64,
    rules: Option<PathBuf>,
    rules_sha256: Option<String>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Provider {
    External,
    Gitleaks,
}

#[derive(Serialize)]
pub struct Report {
    pub policy_sha256: String,
    pub base: Option<String>,
    pub head: Option<String>,
    pub checks: Vec<Decision>,
}

#[derive(Serialize)]
pub struct Decision {
    pub id: String,
    provider: Provider,
    sha256: String,
    pub status: &'static str,
    pub reason: &'static str,
    elapsed_ms: u128,
}

impl Report {
    pub fn ok(&self) -> bool {
        let expected = if self.head.is_some() { "pass" } else { "ready" };
        self.checks.iter().all(|d| d.status == expected)
    }
}

type Failure = &'static str;

fn run(
    root: &Path,
    c: &Check,
    range: Option<&(String, String)>,
) -> Result<(&'static str, &'static str), Failure> {
    let program = verify(root, &c.executable, &c.sha256)?;
    if program
        .metadata()
        .map_err(|_| "missing_file")?
        .permissions()
        .mode()
        & 0o111
        == 0
    {
        return Err("not_executable");
    }
    let rules = match (&c.rules, &c.rules_sha256) {
        (Some(path), Some(pin)) => Some(verify(root, path, pin)?),
        _ => None,
    };
    let Some((base, head)) = range else {
        return Ok(("ready", "verified"));
    };
    runner::invoke(root, c, &program, rules.as_deref(), base, head)
}

fn checked_range(root: &Path, base: &str) -> Result<(String, String), String> {
    let (b, h) = crate::ci::snapshot(root, base)?;
    use crate::util::git;
    if git(&["rev-parse", "--is-shallow-repository"], root) != "false" {
        return Err("policy requires complete history".into());
    }
    if git(
        &[
            "--no-replace-objects",
            "rev-list",
            "--max-count=1",
            &format!("{b}..{h}"),
        ],
        root,
    ) != h
    {
        return Err("empty or invalid policy range".into());
    }
    Ok((b, h))
}

pub fn evaluate(
    root: &Path,
    file: &Path,
    pin: Option<&str>,
    base: Option<&str>,
) -> Result<Report, String> {
    let root = root
        .canonicalize()
        .map_err(|_| "cannot resolve repository")?;
    let (policy, policy_sha256) = load(&root, file, pin)?;
    let range = base.map(|b| checked_range(&root, b)).transpose()?;
    let mut checks = Vec::new();
    for c in policy.checks {
        let start = Instant::now();
        let (status, reason) = run(&root, &c, range.as_ref()).unwrap_or_else(|e| ("error", e));
        if let Some((base, head)) = &range
            && crate::ci::snapshot(&root, base)?.1 != *head
        {
            return Err("HEAD changed during policy checks".into());
        }
        checks.push(Decision {
            id: c.id,
            provider: c.provider,
            sha256: c.sha256,
            status,
            reason,
            elapsed_ms: start.elapsed().as_millis(),
        });
    }
    let (base, head) = range.unzip();
    Ok(Report {
        policy_sha256,
        base,
        head,
        checks,
    })
}
