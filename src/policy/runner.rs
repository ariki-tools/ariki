use super::process::{read_output, wait};
use super::{Check, Failure, Provider};
use serde::Deserialize;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply {
    status: String,
}

pub(super) fn invoke(
    root: &Path,
    c: &Check,
    program: &Path,
    rules: Option<&Path>,
    base: &str,
    head: &str,
) -> Result<(&'static str, &'static str), Failure> {
    let mut child = command(root, c.provider, program, rules, base, head)?
        .spawn()
        .map_err(|_| "launch_failed")?;
    let rx = read_output(&mut child, c.provider);
    let code = wait(&mut child, Duration::from_secs(c.timeout_seconds))?;
    let bytes = rx
        .recv_timeout(Duration::from_secs(1))
        .map_err(|_| "incomplete_output")?
        .map_err(|_| "read_failed")?;
    match c.provider {
        Provider::Gitleaks => gitleaks_result(code, &bytes),
        Provider::External => external_result(code, &bytes),
    }
}

const GITLEAKS_ARGS: [&str; 8] = [
    "git",
    "--redact",
    "--no-banner",
    "--log-level=error",
    "--exit-code=10",
    "--ignore-gitleaks-allow",
    "--gitleaks-ignore-path=/dev/null",
    "--config",
];

fn command(
    root: &Path,
    provider: Provider,
    program: &Path,
    rules: Option<&Path>,
    base: &str,
    head: &str,
) -> Result<Command, Failure> {
    let mut cmd = Command::new(program);
    cmd.current_dir(root)
        .env_clear()
        .env("TMPDIR", std::env::temp_dir())
        .envs([
            ("PATH", "/usr/bin:/bin"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_TERMINAL_PROMPT", "0"),
        ])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    match provider {
        Provider::External => {
            cmd.args(["--base", base, "--head", head])
                .stdout(Stdio::piped());
        }
        Provider::Gitleaks => {
            cmd.args(GITLEAKS_ARGS)
                .arg(rules.ok_or("missing_rules")?)
                .arg(format!("--log-opts={base}..{head}"))
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
        }
    }
    Ok(cmd)
}

type Verdict = Result<(&'static str, &'static str), Failure>;
const CLEAN: (&str, &str) = ("pass", "clean");
const FINDINGS: (&str, &str) = ("findings", "blocking_findings");

fn gitleaks_result(code: i32, errors: &[u8]) -> Verdict {
    // Some scanner versions exit successfully even when git reports an error.
    if !errors.is_empty() {
        return Err("scanner_diagnostic");
    }
    match code {
        0 => Ok(CLEAN),
        10 => Ok(FINDINGS),
        _ => Err("scanner_failed"),
    }
}

fn external_result(code: i32, bytes: &[u8]) -> Verdict {
    if bytes.len() > 4096 {
        return Err("oversized_output");
    }
    let reply: Reply = serde_json::from_slice(bytes).map_err(|_| "invalid_output")?;
    match (code, reply.status.as_str()) {
        (0, "pass") => Ok(CLEAN),
        (1, "findings") => Ok(FINDINGS),
        _ => Err("invalid_result"),
    }
}
