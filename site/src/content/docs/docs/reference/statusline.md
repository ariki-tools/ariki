---
title: Status line
description: Show model spend, context usage, code-health grade, and gate status in Claude Code.
---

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
