//! What each subcommand does; main.rs only parses the command line.

use ariki::adapters::Agent;
use ariki::checks::{Findings, project_score};
use ariki::config::{self, Config};
use ariki::review::{self, Tier};
use ariki::telemetry::{self, Record};
use ariki::util::{repo_root, state_dir, which};
use ariki::{gates, guard, install};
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

pub(crate) fn cmd_init(agents: Vec<Agent>, ci: bool) -> Result<u8, String> {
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
    for line in install::init(&root, &agents, ci).map_err(|e| e.to_string())? {
        println!("  {line}");
    }
    println!("\nnext: ariki doctor · commit .ariki/, .ariki.toml and the agent hook files");
    Ok(0)
}

pub(crate) fn git_pre_push(root: &Path, cfg: &Config) -> (Findings, String) {
    let lines: Vec<String> = stdin_text().lines().map(String::from).collect();
    let base = gates::push_base(root, &lines);
    let mut res = gates::pre_push(root, cfg, &base);
    if res.ok() && cfg.review.mode != "never" {
        let tier = (cfg.review.mode == "always").then_some(Tier::Fast);
        let (ok, report) = review::run_review(root, &base, cfg, tier, None);
        eprintln!("{report}");
        if !ok {
            res.fail(format!(
                "agentic review found {} issues (see above)",
                cfg.review.block_on
            ));
        }
    }
    (res, format!("push (base {})", &base[..base.len().min(10)]))
}

pub(crate) fn cmd_git(event: &str, rest: &[String]) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let (res, name) = match event {
        "pre-commit" => (gates::pre_commit(&root, &cfg), "stage".to_string()),
        "commit-msg" => {
            let file = rest
                .first()
                .map_or_else(|| root.join(".git/COMMIT_EDITMSG"), PathBuf::from);
            let message = std::fs::read_to_string(file).unwrap_or_default();
            (gates::commit_msg(&message, &cfg), "commit-msg".to_string())
        }
        "pre-push" => git_pre_push(&root, &cfg),
        _ => return Ok(0),
    };
    if !res.problems.is_empty() || !res.notes.is_empty() {
        eprintln!("{}", gates::render(&name, &res, 40));
    }
    let (repo, rule, detail) = (
        root.to_string_lossy(),
        format!("git.{event}"),
        res.problems.join("\n"),
    );
    let record = Record {
        agent: "git",
        event,
        repo: &repo,
        decision: if res.ok() { "ok" } else { "fail" },
        rule: &rule,
        detail: &detail,
        ..Record::default()
    };
    telemetry::record(&record, cfg.telemetry.enabled);
    Ok(code(res.ok()))
}

pub(crate) fn cmd_check(stage: bool) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let res = if stage {
        gates::pre_commit(&root, &cfg)
    } else {
        gates::working_changes(&root, &cfg)
    };
    println!(
        "{}",
        gates::render(if stage { "stage" } else { "change" }, &res, 200)
    );
    Ok(code(res.ok()))
}

pub(crate) fn cmd_push_check(base: Option<String>) -> Result<u8, String> {
    let root = root()?;
    let base = base.unwrap_or_else(|| gates::push_base(&root, &[]));
    let res = gates::pre_push(&root, &load(&root)?, &base);
    println!(
        "{}",
        gates::render(&format!("push (base {base})"), &res, 200)
    );
    Ok(code(res.ok()))
}

pub(crate) fn cmd_review(
    base: Option<String>,
    tier: Option<Tier>,
    agents: Vec<Agent>,
) -> Result<u8, String> {
    let root = root()?;
    let cfg = load(&root)?;
    let base = base.unwrap_or_else(|| gates::push_base(&root, &[]));
    let (ok, report) = review::run_review(
        &root,
        &base,
        &cfg,
        tier,
        (!agents.is_empty()).then_some(agents),
    );
    println!("{report}");
    Ok(code(ok))
}

pub(crate) fn cmd_guard(command: &str) -> Result<u8, String> {
    let cfg = config::load(repo_root(&cwd()).as_deref())?;
    let v = guard::check_command(command, &cfg);
    let detail = if v.rule.is_empty() {
        String::new()
    } else {
        format!("  [{}] {}", v.rule, v.reason)
    };
    println!("{}{detail}", v.decision.as_str());
    Ok(code(v.decision == guard::Decision::Allow))
}

pub(crate) fn cmd_stats(days: u32, json: bool) -> Result<u8, String> {
    let stats = telemetry::stats(days).map_err(|e| e.to_string())?;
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
        println!("\nsomething required is missing: see above");
    }
    Ok(code(ok))
}
