# Roadmap

Ordered by value for the effort. Each item names how we will know it works: ariki's own data
(`ariki stats`) should decide what comes next.

## 0.2 · confirm the adapters in daily use
- Run Codex, Antigravity and Cursor sessions under ariki and fix what their real payloads show
  (tool names for edits in agy, `afterFileEdit` in the Cursor CLI, Codex trust flow).
  *Done when:* each adapter has a recorded payload fixture in the test suite.
- `ariki init --global`: user-level hooks for every repository (Claude `~/.claude/settings.json`,
  Codex `~/.codex/hooks.json`, agy `~/.gemini/config/hooks.json`).
- Partly staged files: lint the staged content, not the working copy.

## 0.3 · orchestration
- `ariki run "<task>" --agents claude,codex`: one task, N agents, one git worktree each, the same
  gates; ariki compares the results (kimün score, tests, diff size, cost) and proposes the best.
- Integration with lonko: show ariki's gate status and session cost next to each Claude Code
  session it watches.
- Review panel synthesis: a cheap model merges the panel's findings and removes duplicates.

## 0.4 · a menu-bar app (macOS)
- Per repository: grade, last result of each gate, sessions running and today's spend, from the
  same SQLite database. Notifications when a gate blocks an agent.

## 0.5 · learning from the data
- Weekly report: which rules fire and which get overridden, which agent and model produce code
  that passes the gates first time, cost per 100 lines that survive review.
- Calibrate `cognitive_max`, `risk_fast` and `risk_deep` per repository from that history.
- Opt-in, anonymous sharing of aggregate numbers, so the defaults improve for everyone.

## Later
- A Rust port of the hot path (`ariki hook`) if Python's ~40 ms start-up shows up in `stats`.
- More languages in tier 0 (Elixir `mix format`, Kotlin `ktlint`, Swift `swiftformat`, C/C++
  `clang-format`), Semgrep rules for tier 2.
- MCP server exposing the gates so any agent can ask "is this ready?" before finishing.
