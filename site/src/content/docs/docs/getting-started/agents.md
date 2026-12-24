---
title: Agents
description: How Ariki integrates with Claude Code, Codex, Cursor CLI, and Antigravity.
---

Ariki speaks each coding agent’s hook dialect in `adapters.rs` while keeping all quality policy agent-agnostic.

| CLI | Hook file | Events wired | Notes |
|---|---|---|---|
| **Claude Code** | `.claude/settings.json` | `SessionStart`, `PreToolUse(Bash)`, `PostToolUse(Edit, Write)`, `Stop` | Tested end to end. Session start adds ~60 tokens of project briefing. |
| **Codex** | `.codex/hooks.json` | Same events | Review new or changed hooks in Codex with `/hooks`. Codex cannot prompt, so `ask` rules deny with an explanation. |
| **Antigravity (`agy`)** | `.agents/hooks.json` | `PreToolUse(run_command)`, `PostToolUse(edits)`, `Stop` | Verify with `/hooks`. `agy` cannot answer an edit hook directly, so the Stop gate repeats edit findings. |
| **Cursor CLI** | `.cursor/hooks.json` | `beforeShellExecution`, `afterFileEdit`, `stop` | Use a 2026 build. Ariki writes project-level hooks. |

## Fail-open & stop budget

- Hooks **fail open** on Ariki’s own internal errors so an agent is never trapped.
- After repeated blocked Stop hooks, Ariki allows the session to end with outstanding issues reported.
- Everything sent back to a model is capped so findings stay concise and actionable.

A missing executable or an untrusted hook file can prevent feedback from running at all — verify with `ariki doctor` and a small test edit.
