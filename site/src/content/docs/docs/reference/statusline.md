---
title: Status line
description: Choose a status line for your CLI · Claude Code, Cursor, Antigravity, Codex.
---

Run `ariki statusline --config` with `claude`, `cursor`, `agy` or `codex` to print settings without editing your profile. Codex uses native fields.

Back up your profile. Merge only the printed key and restart the client. Keep your existing command if you have customized it. To undo, restore the previous key.

| Client | Preview | Profile |
| --- | --- | --- |
| Claude Code | `ariki statusline --config claude` | `~/.claude/settings.json` |
| Cursor CLI | `ariki statusline --config cursor` | `~/.cursor/cli-config.json` |
| Antigravity CLI | `ariki statusline --config agy` | `~/.gemini/antigravity-cli/settings.json` |
| Codex CLI | `ariki statusline --config codex` | `~/.codex/config.toml` |

In Codex use `/statusline` or merge `status_line` into the existing `[tui]` table. The native display shows branch, model, context and limits. Run `ariki doctor --hooks` separately for diagnostics.

Cursor refreshes every five seconds. Antigravity keeps its default display. Both send JSON to `ariki statusline --agent CLIENT`. Available session fields vary by client. Session snapshots require a session ID and enabled telemetry.

## Claude Code installation

Install Ariki’s two-line status bar in `~/.claude/settings.json` (creates a backup automatically):

```bash
ariki statusline --install
```

If you already have a custom status line, Ariki keeps yours on top and appends its own two lines below. Pass `--replace` to keep only Ariki’s status line.

```text
Opus 5.5/high · ctx 38% · $2.41 · cache 93% · 5h 41% · 7d 12%
⎇ feat/billing ±4 · health A++ 98.5 · change ✓ · stage ✓ · push ✓
```

- **Line 1:** model and effort, context used, session cost, prompt cache hit rate, and 5-hour / 7-day usage limits.
- **Line 2:** current branch, pending file count, code-health grade at `HEAD` (refreshed in the background), and the latest result of the change, stage, and push gates.
