//! What each subcommand does; main.rs only parses the command line.

mod ci;
pub(crate) use ci::*;
mod doctor;
pub(crate) use doctor::{cmd_codex_events, cmd_codex_inventory, cmd_codex_stream};
mod guide;
pub(crate) use guide::cmd_guide;
mod gate_cmds;
mod git_cmd;
mod policy_cmd;
pub(crate) use policy_cmd::cmd_policy;
mod graph_cmd;
mod index_cmd;
pub(crate) mod knowledge;
mod push;
mod run;
pub(crate) use run::{RunArgs, cmd_run};
mod work;

pub(crate) use gate_cmds::*;
pub(crate) use git_cmd::*;
pub(crate) use graph_cmd::*;
pub(crate) use index_cmd::*;
pub(crate) use work::*;

use ariki::adapters::Agent;
use ariki::checks::project_score;
use ariki::config::{self, Config};
use ariki::telemetry;
use ariki::util::{repo_root, state_dir, which};
use ariki::{guard, install};
use std::io::{IsTerminal, Read};
use std::path::{Path, PathBuf};

pub(crate) const OTEL: &str = "# Send agent telemetry to any OTLP collector (Grafana, Langfuse, Honeycomb, a local one).
# Claude Code: put these in your shell profile or in ~/.claude/settings.json \"env\".
export CLAUDE_CODE_ENABLE_TELEMETRY=1
export OTEL_METRICS_EXPORTER=otlp OTEL_LOGS_EXPORTER=otlp
export OTEL_EXPORTER_OTLP_PROTOCOL=grpc OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
# Prompts and tool contents stay out unless you opt in (OTEL_LOG_USER_PROMPTS=1, OTEL_LOG_TOOL_DETAILS=1).

# Codex: ~/.codex/config.toml (a project config cannot set [otel])
# [otel]
# environment = \"dev\"
# exporter = { otlp-grpc = { endpoint = \"http://localhost:4317\" } }
";

pub(crate) fn cwd() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}

pub(crate) fn root() -> Result<PathBuf, String> {
    repo_root(&cwd()).ok_or_else(|| "not inside a git repository".to_string())
}

pub(crate) fn stdin_text() -> String {
    let mut input = String::new();
    if !std::io::stdin().is_terminal() {
        let _ = std::io::stdin().read_to_string(&mut input);
    }
    input
}

pub(crate) fn load(root: &Path) -> Result<Config, String> {
    config::load(Some(root))
}

pub(crate) fn code(ok: bool) -> u8 {
    u8::from(!ok)
}

pub(crate) fn cmd_init(agents: Vec<Agent>, ci: bool, no_git_hooks: bool) -> Result<u8, String> {
    let root = root()?;
    let mut agents = agents;
    if agents.is_empty() {
        agents = Agent::ALL
            .into_iter()
            .filter(|a| which(a.binary()))
            .collect();
    }
    if agents.is_empty() {
        agents.push(Agent::Claude);
    }
    for line in install::configure(&root, &agents, ci, !no_git_hooks).map_err(|e| e.to_string())? {
        println!("  {line}");
    }
    let cfg = load(&root)?;
    println!("\nnext: ariki doctor · {}", how_to_commit(&root, &cfg));
    Ok(0)
}

pub(crate) fn cmd_guard(command: &str, json: bool) -> Result<u8, String> {
    let cfg = config::load(repo_root(&cwd()).as_deref())
        .map_err(|err| format!("No guard decision. {err}"))?;
    let v = guard::check_command(command, &cfg);
    render_guard(&v, json);
    Ok(code(v.decision == guard::Decision::Allow))
}

pub(crate) fn cmd_explain(rule: &str, json: bool) -> Result<u8, String> {
    let v = guard::explain(rule).ok_or("Unknown guard rule. Use the code shown by Ariki.")?;
    render_guard(&v, json);
    Ok(0)
}

fn render_guard(v: &guard::Verdict, json: bool) {
    if json {
        println!("{}", v.diagnostic());
        return;
    }
    let detail = if v.rule.is_empty() {
        String::new()
    } else {
        format!("  [{}] {}", v.rule, v.reason)
    };
    println!("{}{detail}", v.decision.as_str());
}

pub(crate) fn cmd_stats(days: u32, json: bool) -> Result<u8, String> {
    let stats = telemetry::stats(days).map_err(|e| match e {
        rusqlite::Error::InvalidPath(_) => "Cannot verify telemetry storage. Use an absolute directory outside Git with no links or shared write access. Check the owner and permissions of ariki.db and its SQLite companions.".to_string(),
        _ => e.to_string(),
    })?;
    let text = if json {
        serde_json::to_string_pretty(&stats).map_err(|e| e.to_string())?
    } else {
        telemetry::render(&stats)
    };
    println!("{text}");
    Ok(0)
}

pub(crate) fn cmd_refresh(path: Option<PathBuf>) -> Result<u8, String> {
    if let Some(root) = repo_root(&path.unwrap_or_else(cwd)) {
        project_score(&root);
        let _ = std::fs::remove_file(state_dir(&root).join("refresh.lock"));
    }
    Ok(0)
}

pub(crate) fn cmd_setup(apply: bool) -> Result<u8, String> {
    let root = repo_root(&cwd());
    println!(
        "ariki setup{}",
        if apply {
            ""
        } else {
            " (plan; run with --yes to install)"
        }
    );
    let ok = ariki::setup::setup(root.as_deref(), apply);
    if !ok {
        println!("\nSetup incomplete. Review the tool and project messages above.");
    }
    Ok(code(ok))
}
