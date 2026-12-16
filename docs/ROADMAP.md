# Roadmap

For the current opt-in documentation checks, see the [configuration guide](../README.md#keep-instructions-close-to-the-change).
The gate detects missing companion edits. Assessing whether examples still describe
the code remains a review task.

Ordered by value for the effort. Each item names how we will know it works: ariki's own data
(`ariki stats`) should decide what comes next.

## 0.3 · distribution
- Release binaries for macOS and Linux on every tag, a Homebrew tap (`ariki-tools/tap`), and
  `cargo install ariki` from crates.io.
- The ariki.tools site: what it is, install, the tiers, the research.

## 0.4 · local CI and agent-specific checks
The survey behind these items: [TOOLING_RESEARCH.md](TOOLING_RESEARCH.md).
- ~~`ariki ci` with `--signoff`, worktrees (`ariki wt`), main protected, just as the task
  runner~~ (done). *Next:* ariki's own pull requests merge on `ariki/ci` plus DCO once the repo
  is public; `ariki wt land` for repositories without a remote.
- ~~ast-grep rules for agent mistakes; typos and zizmor; osv-scanner and cargo-deny when a
  lockfile changes, and lockfile changes as a review-risk factor~~ (done).
- ~~Quality profiles per stack: Go (golangci-lint), SQL migrations (squawk), workflows
  (zizmor), spelling (typos), Protobuf (buf), shell format (shfmt), through `mise x` when
  pinned, and `doctor` listing them with their pinned versions~~ (done). *Next:* `buf breaking`
  against the base at push, svelte-check and flutter analyze.
- ~~The code graph: calls a change left behind, at stop and in review; `ariki graph callers`
  and `impact`~~ (done). *Next:* [RFC 0001](rfcs/0001-code-graph.md): kimün resolves which function
  a call reaches (Go and Dart first, then Rust and TypeScript) and reads coverage; ariki gates
  on it at stop, commit and push, and serves it through `ariki mcp`. ~~Stop and review read
  kimün's removed functions; precise indexes built in the background by state (`ariki
  index`)~~ (done).
- `ariki handoff`: a context handoff built from verifiable state (gates, findings, diff, cost),
  injected at session start.
- `ariki stats --by model`, and an rtk on/off comparison of cost per session.

## 0.5 · confirm the adapters in daily use
- Run Codex, Antigravity and Cursor sessions under ariki and fix what their real payloads show
  (tool names for edits in agy, `afterFileEdit` in the Cursor CLI, Codex trust flow).
  *Done when:* each adapter has a recorded payload fixture in the test suite.
- `ariki init --global`: user-level hooks for every repository (Claude `~/.claude/settings.json`,
  Codex `~/.codex/hooks.json`, agy `~/.gemini/config/hooks.json`).
- Partly staged files: lint the staged content, not the working copy.

## 0.6 · orchestration
- `ariki run "<task>" --agents claude,codex`: one task, N agents, one git worktree each, the same
  gates; ariki compares the results (kimün score, tests, diff size, cost) and proposes the best.
- Integration with lonko: show ariki's gate status and session cost next to each Claude Code
  session it watches.
- Review panel synthesis: a cheap model merges the panel's findings and removes duplicates.

## 0.7 · a menu-bar app (macOS)
- Per repository: grade, last result of each gate, sessions running and today's spend, from the
  same SQLite database. Notifications when a gate blocks an agent.

## 0.8 · learning from the data
- `ariki eval`: fixture tasks that tempt each gate, run headless per agent and model, to validate
  the harness when a model or AGENTS.md changes.
- Affected-tests selection (testmon, vitest, nextest) and diff-scoped mutation testing in the
  review tier; opt-in performance budgets with hyperfine.
- Weekly report: which rules fire and which get overridden, which agent and model produce code
  that passes the gates first time, cost per 100 lines that survive review.
- Calibrate `cognitive_max`, `risk_fast` and `risk_deep` per repository from that history.
- Opt-in, anonymous sharing of aggregate numbers, so the defaults improve for everyone.

## Later
- Pluggable health engines: the score behind the stage and push gates comes from kimün today;
  define the small interface ariki needs (file score, function complexity, project score) so other
  analyzers can provide it.
- Ask kimün to publish its analyzers as a library crate, so the stage gate can measure in memory
  instead of through temporary directories and processes.
- Fewer `git` processes per status-line render (today ~60 ms, most of it in git).
- More languages in tier 0 (Elixir `mix format`, Kotlin `ktlint`, Swift `swiftformat`, C/C++
  `clang-format`), Semgrep rules for tier 2.
- MCP server exposing the gates so any agent can ask "is this ready?" before finishing.
