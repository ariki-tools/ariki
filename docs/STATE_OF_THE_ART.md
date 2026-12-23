# State of the art: developer experience with coding agents (December 2026)

What ariki is built on, and why. Each section ends with the decision it led to.
Corrections and new evidence are welcome: open an issue or a pull request.

## 1. Every major agent CLI now has lifecycle hooks, with different dialects

| CLI | Project file | Events ariki uses | Block a command | Force the agent to keep working |
|---|---|---|---|---|
| Claude Code | `.claude/settings.json` | SessionStart, PreToolUse, PostToolUse, Stop (35 events in total) | `hookSpecificOutput.permissionDecision: deny\|ask` | Stop → `{"decision":"block","reason":…}`; `stop_hook_active` guards loops |
| Codex CLI | `.codex/hooks.json` (or `[hooks]` in config.toml) | SessionStart, PreToolUse, PostToolUse, Stop | same shape as Claude; no `ask` | Stop → `{"decision":"block"}`; project hooks must be trusted (`/hooks`) |
| Antigravity CLI (`agy`) | `.agents/hooks.json` | PreToolUse, PostToolUse, Stop (+ Pre/PostInvocation) | `{"decision":"deny"}` (also `ask`, `force_ask`…) | Stop → `{"decision":"continue"}`; `continuationActive` guards loops |
| Cursor CLI | `.cursor/hooks.json` | beforeShellExecution, afterFileEdit, stop | `{"permission":"deny"}` | stop → `{"followup_message":…}` |

Caveats found in the field: Cursor's user-level hooks were reported not to load in the CLI on
macOS (project-level ones do), and `stop` did not fire in some `-p` builds. Agy reads hooks only from
`.agents/hooks.json` and `~/.gemini/config/hooks.json`, not from its `settings.json`. Hooks
generally **fail open**: a crashed hook lets the action through. Codex requires trusting each hook's
hash before it runs.

**Decision:** one dispatcher (`ariki hook <agent> <event>`) with a thin adapter per CLI. Policy
lives once; a new CLI is one adapter. ariki fails open on its own errors, loudly, and never traps an
agent (at most three blocked stops in a row).

Sources: [Claude Code hooks](https://code.claude.com/docs/en/hooks) ·
[Codex hooks](https://developers.openai.com/codex/hooks) ·
[Antigravity hooks](https://antigravity.google/docs/hooks) ·
[Cursor hooks](https://cursor.com/docs/agent/hooks) ·
[Cursor CLI user-level hooks report](https://forum.cursor.com/t/cursor-cli-2026-11-05-macos-user-level-cursor-hooks-json-is-never-loaded-project-level-cursor-hooks-json-works/177989) ·
[GitButler: Cursor hooks deep dive](https://blog.gitbutler.com/cursor-hooks-deep-dive)

## 2. Fast, tiered feedback beats one big gate

Agents iterate in seconds; a gate that takes a minute gets skipped (`--no-verify`) or makes the
agent wait and burn context. Teams report pre-commit hooks of 20–30 s as the main friction, and
monorepos with several languages make it worse.

**Decision:** five tiers, each narrower and cheaper than the next:

1. **Edit** (agent hook, ~25 ms with kimün): linters on the file just written, functions above
   cognitive complexity 15.
2. **Agent stop / commit**: only the change. At commit time, only **the stage**: each staged file
   is materialized from the index and from HEAD into temporary directories and compared file by
   file and function by function. Untouched code and unstaged work cannot fail it. Sub-second.
3. **Push**: full kimün against the base of the push (score trend, floor grade, duplication,
   infrastructure smells, dead doc references, agent-context budget) plus the project's tests.
4. **Agentic review**, only when the risk calls for it (section 4).
5. **CI**: the same as push, as the source of truth for contributors without ariki.

## 3. Git hooks: named hooks in git config

Git 2.54+ runs several named hooks per event from configuration (`hook.<name>.event`,
`hook.<name>.command`, optionally `parallel`), which ends the fight between hook managers
(husky, lefthook, pre-commit, overcommit) over `.git/hooks`.

**Decision:** ariki registers `ariki-stage`, `ariki-commit-msg` and `ariki-push` directly in each
clone's `.git/config`, with an inline command that runs no file from the working tree. They
coexist with anything else. On older git it falls back to classic hook files and never overwrites
a foreign one.

*Revised in 0.3:* versions 0.1–0.2 kept the hooks in a versioned config file inside the
repository, pulled in with `include.path`. A security review showed that an included
file is applied as local config, so a pull request could add `core.fsmonitor`, `core.sshCommand`
or a hook and run code on the next `git status` of whoever checks it out. `ariki init` now removes
that include, and `ariki doctor` warns about any include of a file in the working tree.

## 4. Spend model tokens where static analysis cannot see

Agentic review finds what metrics cannot (authorization logic, race conditions, misuse of an API),
but on every push it is slow and expensive, and its noise teaches people to ignore it.

**Decision:** a risk score from the diff (size, spread, sensitive paths such as auth, migrations,
CI and infra, callers without tests from `km impact`, and the drop in kimün score) routes the change:
no review, one agent with a fast model, or a panel of different vendors with deep models in
parallel. Disagreement between vendors is a signal; agreement is cheap to trust. Only findings at
`block_on` severity (default: CRITICAL) block.

## 5. Context files: one source, small, measured

`AGENTS.md` has become the cross-agent convention (Codex, Cursor, Antigravity, and Claude through an
`@AGENTS.md` import). The evidence on whether it helps is mixed: one 2026 study found lower runtime
and output tokens with it; another found no gain in task success and a cost increase above 20%.
Both agree that size matters: the file loads on every request.

**Decision:** `AGENTS.md` is the single source, `CLAUDE.md` contains only `@AGENTS.md`, the template
keeps to what code cannot tell, and `km docs context --max-tokens` enforces a budget at push.

Sources: [On the impact of AGENTS.md files on efficiency (arXiv 2601.20404)](https://arxiv.org/html/2601.20404) ·
[AAIF: how AGENTS.md cut token usage](https://aaif.io/blog/devex-for-your-agents-how-agents-md-cut-token-usage-and-cost) ·
[vLLM: editing agent instructions (size budgets)](https://docs.vllm.ai/en/latest/contributing/editing-agent-instructions/) ·
[Phil Schmid: writing a good AGENTS.md](https://www.philschmid.de/writing-good-agents)

## 6. Token hygiene

The cheapest token is the one that never enters the context. Large tool outputs (test logs, full
metric tables, `gh` hints) are the main avoidable cost; teams report up to ~50% fewer tokens by
capping command output.

**Decision:** everything ariki sends to a model is capped (`max_feedback_lines`), it asks km for
`--format short`, the session briefing is about 60 tokens, and the status line shows prompt-cache
hit ratio and context use so waste is visible while it happens.

## 7. Guardrails: block the shortcuts, leave the sandbox to the sandbox

Agents under pressure skip gates (`--no-verify`, `core.hooksPath`, `HUSKY=0`), force-push, discard
work (`reset --hard`), or read credentials into their context. Dedicated security layers have
appeared: Gen Digital's open-source **Sage** checks commands, URLs and file writes against 200+
rules through the same hook systems (Claude Code, Cursor); Snyk and Sonar ship hook-based
guardrails too.

**Decision:** ariki's guard targets the quality process (no skipping gates, no rewriting shared
history, humans approve destructive commands and credential reads). It complements, not replaces, a
sandbox and a security layer such as Sage; run both.

Sources: [Sage (Help Net Security)](https://www.helpnetsecurity.com/2026/03/09/open-source-tool-sage-security-layer-ai-agents/) ·
[Gen Digital announcement](https://www.gendigital.com/blog/news/company-news/sage-ai-agent-security) ·
[Sonar: Claude Code hooks](https://www.sonarsource.com/blog/claude-code-hooks-and-how-sonar-vortex-verifies-ai-code/) ·
[Snyk Studio hook guardrails](https://updates.snyk.io/snyk-studio-introducing-asynchronous-hooks-based-guardrails-for-ai-agents/)

## 8. Orchestration: worktrees are the primitive, coordination is still human

Running several agents in parallel has converged on git worktrees (one directory and branch per
agent, one object store). Tools differ in surface: Conductor (macOS app, Claude Code/Codex),
Claude Squad (tmux TUI, AGPL), Vibe Kanban (board; its maintenance status is uncertain), and
**lonko** (Rust TUI by kimün's author to watch and steer Claude Code sessions in tmux). Reviews
agree that they solve parallel execution but leave task alignment and merging to the human.

**Decision:** ariki does not build another session manager. It makes every session, in any of
those tools, pass the same gates, and recommends lonko for watching Claude Code sessions. The
roadmap covers a menu-bar view of ariki's data.

Sources: [Addy Osmani: the code agent orchestra](https://addyosmani.com/blog/code-agent-orchestra/) ·
[Conductor workflows](https://www.conductor.build/workflows) ·
[Claude Squad](https://dev.to/stevengonsalvez/claude-squad-run-multiple-ai-agents-in-parallel-without-the-mess-1hfl) ·
[Aviator: the rise of coding agent orchestrators](https://aviator.co/blog/the-rise-of-coding-agent-orchestrators) ·
[lonko](https://github.com/lnds/lonko)

**Related research.** [What Ariki can learn from AWS AI-DLC](AI_DLC_RESEARCH.md)
compares live hook verification, review evidence and cross-client handoffs.
It proposes experiments and identifies which workflow responsibilities stay
with users and teams.

## 9. Observability: OpenTelemetry for cost, local events for the process

Claude Code exports metrics (`claude_code.token.usage`, `claude_code.cost.usage`, commits, pull
requests, lines changed), events and, in beta, traces over OTLP; Codex has an `[otel]` section.
Backends such as Langfuse, CloudWatch Coding Agent Insights, Dynatrace and the self-hosted AI
Observer consume them. None of them knows *why* a hook blocked an agent or how long the gates take.

**Decision:** ariki keeps a local SQLite log of every hook, gate and review (decision, rule,
latency), plus per-session spend from the status line. `ariki stats` answers: which rules fire, how
slow each gate is, what each model costs per 100 lines changed. `ariki otel` prints the settings to
send the agents' own telemetry to any OTLP backend. Nothing leaves the machine unless you send it.

Sources: [Claude Code monitoring](https://code.claude.com/docs/en/monitoring-usage) ·
[Codex config reference](https://developers.openai.com/codex/config-reference) ·
[AWS: Claude Code with CloudWatch and OTel](https://aws.amazon.com/blogs/mt/analyzing-claude-code-usage-with-cloudwatch-and-opentelemetry/) ·
[Langfuse: tracing coding agents](https://langfuse.com/resources/engineering/coding-agent-tracing) ·
[AI Observer](https://github.com/tobilg/ai-observer)

## 10. Kimün as the static core

[Kimün](https://kimun.tools) (`km`) grades code health (cognitive complexity, duplication,
indentation, Halstead effort, file size) and adds git-aware analysis (hotspots, coupling, the impact
of a diff and the callers without tests, ownership), infrastructure security smells and the agent
context budget, all with `--format short|json` for agents. It measures its own 19k-line source in
about 0.1 s, fast enough for every tier above.

## Field notes from early adopters

- A km gate on changed files with `--fail-below A-` stopped tangled code three times in a few days
  (a personal Astro site). km does not analyze `.astro` files: check `km loc` for your languages.
- Pre-commit hooks that also build take 20–30 s and get resented: keep builds for push.
- Verbose tool output (`gh` hints, full tables) is a recurring token sink.
- Monorepos (Go, TypeScript, Dart, SQL/HCL) want path filtering: `km impact --affected` lists only
  the projects a diff reaches.
