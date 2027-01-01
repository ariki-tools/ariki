//! The `ariki` command line.

mod commands;

use ariki::adapters::{Agent, Kind};
use ariki::review::Tier;
use ariki::util::{home, repo_root};
use ariki::{hooks, install, statusline, worktree};
use clap::{Parser, Subcommand};
use commands::*;
use std::path::PathBuf;
use std::process::ExitCode;

/// Keep code quality at its best while agents write it: tiered gates, guardrails, observability.
#[derive(Parser)]
#[command(
    name = "ariki",
    version,
    about,
    after_help = "ariki is Rapa Nui for \"chief\": the one who keeps the whole crew working well. https://ariki.tools/name/"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Wait for local capacity, then run a program once without a shell
    Run(RunArgs),
    /// Compare the revisions of a local CI report from stdin with a trusted checkout
    Handoff {
        /// Trusted local comparison reference, supplied independently of the report
        #[arg(long)]
        base: String,
        /// Print a bounded report without paths, commands or raw diagnostics
        #[arg(long)]
        json: bool,
    },
    /// Show the next step for your project without installing anything
    Guide,
    /// Check existing Ariki hook registrations. For branches use ariki wt sync
    Sync {
        /// Report drift without writing files or granting trust
        #[arg(long, required = true)]
        check: bool,
        /// Emit a schema 1 report
        #[arg(long)]
        json: bool,
    },
    /// Wire this repository: git hooks, agent hooks, AGENTS.md, config
    Init {
        /// Comma-separated agents (default: the installed ones)
        #[arg(long, value_delimiter = ',')]
        agents: Vec<Agent>,
        /// Also write .github/workflows/ariki.yml
        #[arg(long)]
        ci: bool,
        /// Leave Git hooks alone when another manager runs the gates
        #[arg(long)]
        no_git_hooks: bool,
    },
    /// Entry point for agent CLI hooks (reads the CLI's JSON on stdin)
    Hook { agent: Agent, event: Kind },
    /// Entry point for git hooks
    Git { event: String, rest: Vec<String> },
    /// Gate the uncommitted changes now (what the agent stop hook runs)
    Check {
        /// Only the stage, as pre-commit does
        #[arg(long)]
        stage: bool,
    },
    /// Run the full pre-push gate now
    PushCheck {
        /// Git ref to compare against (default: the upstream merge base)
        #[arg(long)]
        base: Option<String>,
    },
    /// Verify a trusted policy or check a committed range
    Policy {
        #[arg(long)]
        file: PathBuf,
        #[arg(long)]
        policy_sha256: Option<String>,
        /// Verify files without starting any checker
        #[arg(long, conflicts_with = "base")]
        explain: bool,
        #[arg(long, required_unless_present = "explain")]
        base: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// The local CI: push gates, secrets, lint, tests and extra steps in parallel, on HEAD
    Ci(CiArgs),
    /// Worktrees: every change in its own branch and folder, never on the base branch
    Wt {
        #[command(subcommand)]
        action: WtAction,
    },
    /// Agentic review of the branch, routed by risk
    Review {
        #[arg(long)]
        base: Option<String>,
        /// Override the risk routing
        #[arg(long)]
        tier: Option<Tier>,
        #[arg(long, value_delimiter = ',')]
        agents: Vec<Agent>,
    },
    /// The code graph: who calls a function, what a change leaves behind
    Graph {
        #[command(subcommand)]
        action: GraphAction,
    },
    /// Compare documented decisions with a reference
    Knowledge {
        #[command(subcommand)]
        action: KnowledgeAction,
    },
    /// Test a shell command against the guard rules
    Guard {
        command: String,
        #[arg(long)]
        json: bool,
    },
    /// Explain a guard rule without running a command or reading project configuration
    Explain {
        rule: String,
        #[arg(long)]
        json: bool,
    },
    /// Render client status or print a configuration snippet
    Statusline {
        /// Print client settings without changing any files
        #[arg(long,conflicts_with_all=["install","settings","replace","with","agent"])]
        config: Option<Agent>,
        /// Attribute the JSON payload to a command-based client (default claude)
        #[arg(long,conflicts_with_all=["install","settings","replace"])]
        agent: Option<Agent>,
        /// Set it in your Claude Code settings (a status line you already have stays on top)
        #[arg(long)]
        install: bool,
        /// With --install: drop the status line you had instead of keeping it
        #[arg(long)]
        replace: bool,
        #[arg(long)]
        settings: Option<PathBuf>,
        /// Your own status line command, run first with the same input
        #[arg(long)]
        with: Option<String>,
    },
    /// What the hooks and gates did, and what sessions cost
    Stats {
        /// Include only rows recorded under this Git worktree's exact root path
        #[arg(long)]
        current_checkout: bool,
        #[arg(long, default_value_t = 7)]
        days: u32,
        #[arg(long)]
        json: bool,
    },
    /// Which tools are installed and what this repository has wired
    Doctor {
        /// Inspect hook registrations, test adapters and show seven days of local evidence
        #[arg(long)]
        hooks: bool,
        /// Compare only one current Codex hooks/list data entry from stdin (JSON, max 256 KiB)
        #[arg(long, requires="hooks", conflicts_with_all=["fix","retired_hook","approve_commands","forget_commands"])]
        codex_inventory_stdin: bool,
        /// Diagnose Codex hook outcomes offline from a JSON snapshot (max 256 KiB)
        #[arg(long, requires="hooks", conflicts_with_all=["codex_inventory_stdin","fix","retired_hook","approve_commands","forget_commands"])]
        codex_events_stdin: bool,
        /// Follow paired synchronous Codex notifications on stdin (inventory then JSONL)
        #[arg(long, requires="hooks", conflicts_with_all=["codex_inventory_stdin","codex_events_stdin","fix","retired_hook","approve_commands","forget_commands"])]
        codex_stream_stdin: bool,
        /// Approve the reviewed local Git commands interactively for this checkout
        #[arg(long,requires="hooks",conflicts_with_all=["fix","retired_hook","forget_commands"],value_name="ID")]
        approve_commands: Option<String>,
        /// Forget this checkout's Git command approval
        #[arg(long,requires="hooks",conflicts_with_all=["fix","retired_hook"])]
        forget_commands: bool,
        /// Back up and remove exact duplicate Ariki project entries after confirmation
        #[arg(long, requires = "hooks")]
        fix: bool,
        /// Flag a retired absolute user hook path (repeatable)
        #[arg(long, requires = "hooks", value_name = "PATH")]
        retired_hook: Vec<PathBuf>,
    },
    /// Install the tools ariki uses here (git, kimün, gitleaks, your languages' linters)
    Setup {
        /// Run the installs (Homebrew or cargo; never sudo). Without it, only show the plan
        #[arg(long, short)]
        yes: bool,
    },
    /// Configure per-user Homebrew upgrades at session start
    Updates(ariki::updates::Options),
    /// Print OpenTelemetry settings for Claude Code and Codex
    Otel,
    /// Build the precise indexes the project chose (scip-go, scip-dart, ...), kept by state
    Index {
        /// Start it detached and return at once
        #[arg(long)]
        background: bool,
        /// Show how the last run went
        #[arg(long)]
        status: bool,
        /// An automatic run (a commit, a session start): only in a clone trusted by a run by hand
        #[arg(long, hide = true)]
        auto: bool,
    },
    /// Recompute the cached kimün score (used by the status line)
    #[command(hide = true)]
    Refresh { path: Option<PathBuf> },
}

#[derive(Subcommand)]
enum WtAction {
    /// A new branch and worktree from the freshest base, or stacked on another branch
    New {
        name: String,
        /// Stack it on this branch: sync then keeps it up to date with that one
        #[arg(long)]
        from: Option<String>,
    },
    /// The worktrees, their branch and how far behind the base they are
    List,
    /// Update branches. To check hook registrations use ariki sync --check
    Sync {
        #[arg(long)]
        all: bool,
    },
    /// Fetch and fast-forward the base only (what session start runs in the background)
    #[command(hide = true)]
    SyncBase,
    /// Remove worktrees whose work has landed; never one with work found nowhere else
    Clean {
        /// Only say what would be removed
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Subcommand)]
enum KnowledgeAction {
    /// Check a Markdown table from stdin against the installed guard catalog or a reference
    Check {
        /// Compare IDs and values with a reviewed three-column Markdown table
        #[arg(long, value_name = "REFERENCE.md")]
        against: Option<PathBuf>,
        /// Print a bounded schema 1 report without input text
        #[arg(long)]
        json: bool,
    },
}

fn dispatch(cmd: Cmd) -> Result<u8, String> {
    match cmd {
        Cmd::Run(args) => cmd_run(args),
        Cmd::Sync { json, .. } => Ok(install::sync::check(root().ok().as_deref(), json)),
        Cmd::Handoff { base, json } => Ok(ariki::ci::handoff::check(
            root().ok().as_deref(),
            &base,
            json,
        )),
        Cmd::Guide => cmd_guide(),
        Cmd::Init {
            agents,
            ci,
            no_git_hooks,
        } => cmd_init(agents, ci, no_git_hooks),
        Cmd::Hook { agent, event } => Ok(hooks::main(agent, event, &stdin_text()) as u8),
        Cmd::Git { event, rest } => cmd_git(&event, &rest),
        Cmd::Check { stage } => cmd_check(stage),
        Cmd::PushCheck { base } => cmd_push_check(base),
        Cmd::Review { base, tier, agents } => cmd_review(base, tier, agents),
        Cmd::Policy {
            file,
            policy_sha256,
            base,
            json,
            ..
        } => cmd_policy(file, policy_sha256, base, json),
        Cmd::Ci(args) => cmd_ci(args),
        Cmd::Wt { action } => match action {
            WtAction::New { name, from } => cmd_wt_new(&name, from.as_deref()),
            WtAction::List => cmd_wt_list(),
            WtAction::SyncBase => cmd_wt_lines(|root, cfg| {
                vec![worktree::sync_base(root, &worktree::base_branch(root, cfg))]
            }),
            WtAction::Sync { all } => cmd_wt_lines(|root, cfg| worktree::sync(root, cfg, all)),
            WtAction::Clean { dry_run } => {
                cmd_wt_lines(|root, cfg| worktree::clean(root, cfg, !dry_run))
            }
        },
        Cmd::Knowledge {
            action: KnowledgeAction::Check { json, against },
        } => Ok(knowledge::check(json, against.as_deref())),
        Cmd::Graph { action } => cmd_graph(action),
        Cmd::Guard { command, json } => cmd_guard(&command, json),
        Cmd::Explain { rule, json } => cmd_explain(&rule, json),
        Cmd::Statusline {
            install: true,
            replace,
            settings,
            ..
        } => {
            let path = settings.unwrap_or_else(|| home().join(".claude/settings.json"));
            println!(
                "{}",
                install::install_statusline(&path, replace).map_err(|e| e.to_string())?
            );
            Ok(0)
        }
        Cmd::Statusline {
            config: Some(agent),
            ..
        } => {
            println!("{}", statusline::snippet(agent)?);
            Ok(0)
        }
        Cmd::Statusline {
            agent: Some(Agent::Codex),
            ..
        } => Err("Codex uses native fields. Run ariki statusline --config codex.".into()),
        Cmd::Statusline { agent, with, .. } => Ok(statusline::render(
            &stdin_text(),
            with.as_deref(),
            agent.unwrap_or(Agent::Claude),
        ) as u8),
        Cmd::Stats {
            days,
            json,
            current_checkout,
        } => cmd_stats(days, json, current_checkout),
        Cmd::Doctor {
            codex_stream_stdin: true,
            ..
        } => cmd_codex_stream(),
        Cmd::Doctor {
            codex_events_stdin: true,
            ..
        } => cmd_codex_events(),
        Cmd::Doctor {
            codex_inventory_stdin: true,
            ..
        } => cmd_codex_inventory(),
        Cmd::Doctor {
            approve_commands: Some(id),
            ..
        } => install::manage_commands(&root()?, Some(&id)),
        Cmd::Doctor {
            forget_commands: true,
            ..
        } => install::manage_commands(&root()?, None),
        Cmd::Doctor {
            hooks: true,
            approve_commands: None,
            forget_commands: false,
            fix,
            retired_hook,
            ..
        } => ariki::wiring::health::report(&root()?, fix, &retired_hook),
        Cmd::Doctor { .. } => {
            println!("{}", install::doctor(repo_root(&cwd()).as_deref()));
            Ok(0)
        }
        Cmd::Updates(options) => options.apply().map(|()| 0).map_err(|e| e.to_string()),
        Cmd::Setup { yes } => cmd_setup(yes),
        Cmd::Otel => {
            print!("{OTEL}");
            Ok(0)
        }
        Cmd::Index {
            background,
            status,
            auto,
        } => cmd_index(background, status, auto),
        Cmd::Refresh { path } => cmd_refresh(path),
    }
}

fn main() -> ExitCode {
    match dispatch(Cli::parse().cmd) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("ariki: {err}");
            ExitCode::from(1)
        }
    }
}
