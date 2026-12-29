---
title: Enable hooks
description: Wire Ariki into Git and your coding agents without replacing your existing hook managers or linters.
---

A hook is a command that runs automatically on an event such as an edit, commit, or push. Start from a clean working tree in a trusted repository on its own branch:

```bash
git switch -c chore/ariki
ariki init
ariki doctor
git hook list pre-commit
git hook list pre-push
git status --short
```

Look for `ariki-stage` and `ariki-push` on Git 2.54+. Review each generated file before committing. Each clone registers its own local Git hooks.

To keep your current credits, set [`agent_attribution = "preserve"`](/docs/reference/configuration/#agent-attribution) under `[commit]` before running `ariki init`.

## Generated files

| File | Commit it? | What it does |
|---|---|---|
| `.ariki.toml` | yes | Thresholds and switches (only what differs from defaults) |
| `.git/config` | no | Local named Git hooks `ariki-stage`, `ariki-commit-msg`, `ariki-push`, and `ariki-index` |
| `justfile` | yes | Ecosystem tasks (`just test`, `just lint`, `just fmt`, `just ci`); existing ones are only read |
| `.kimun.toml` | yes | Code-health analyzer calibrated to your repository (`km init`) |
| `.claude/settings.json`, `.codex/hooks.json`, `.agents/hooks.json`, `.cursor/hooks.json` | yes | Agent lifecycle hooks, merged with existing entries |
| `AGENTS.md`, `CLAUDE.md` | yes | Ariki adds one AI credit instruction to `AGENTS.md` for Codex, Cursor and Antigravity. For Claude Code it uses `.claude/settings.json`. |
| `.github/workflows/ariki.yml` | yes | Written with `--ci`: push-tier checks on pull requests |

:::note[Why Git hooks live in local `.git/config`]
A versioned config pulled in via `include.path` would let any branch set `core.fsmonitor` or run arbitrary commands on checkout. `ariki doctor` warns about any such include, and `ariki init` removes the legacy include used before 0.3.
:::

## Respecting your existing setup

`ariki init` inspects the repository before writing anything, adds only what is missing, and reports what it kept:

- **Hook managers:** husky, lefthook, pre-commit, simple-git-hooks, and lint-staged keep running. At commit, Ariki reads their config and skips linters (and gitleaks) they already run; during agent edits, it still runs them all.
- **Style & formatters:** eslint or prettier configs run from `node_modules/.bin` instead of biome; `[tool.black]` without ruff config uses black instead of `ruff format`.
- **Commands:** `checks.lint` and `checks.test` detect `just`, `npm`, `make`, or ecosystem defaults (`cargo clippy`, `go vet`).
- **Agent settings**. `ariki init` appends missing Ariki commands and preserves existing hooks, their order, matchers and timeouts. Use `ariki doctor --hooks` to review custom settings and duplicates. Invalid JSON stops installation. Ariki leaves the file untouched and creates no backup.
- **Status line:** Your existing Claude Code status line stays on top unless you pass `--replace`.

For safety, installation stops if a selected hook settings file or its parent directory is a symbolic link. If Ariki flags an ambiguous command such as `$HOME/bin/ariki hook codex stop`, review the file before retrying. Use `ariki` directly or a literal absolute path to the executable. Enclose a path containing spaces in single quotes. An Ariki handler with the wrong nesting or a missing required type also stops installation.

If `ariki doctor --hooks` reports `invalid handler (review)`, check the event structure. For `ambiguous launcher (review)`, inspect the indirect command before installing. For example, a valid Codex group inside `hooks.Stop` looks like this.

```json
{"hooks":[{"type":"command","command":"ariki hook codex stop","timeout":180}]}
```

Confirm hook delivery with a small edit in your client and inspect `ariki stats`. Always keep independent server CI for contributors without local hooks.
