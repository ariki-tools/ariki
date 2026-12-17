---
title: Troubleshooting
description: Common issues with Git hooks, agent trust, partial staging, monorepos, and duplicate linters.
---

## The hooks do not run

Run `ariki doctor` to inspect wiring and `git hook list pre-commit` to see what Git will execute. Named hooks require Git 2.54+; on older Git versions Ariki writes classic hook files without overwriting existing ones. In Codex, trust project hooks with `/hooks`.

## A check failed — what next?

Read the reported file name and rule, reproduce locally with `ariki check --stage`, fix the issue, stage the fix, and retry. If a tool is missing, check `ariki doctor` and `ariki setup`.

## Do the docs still match the code?

Kimün validates dead links and the agent context budget:

```bash
km docs refs --fail-on-dead
km docs context --max-tokens 12000
```

Enable `stale_docs = true` under `[gate]` to require doc updates alongside linked code changes, and use `km docs stale` to inspect older backlog.

## Only part of a file is staged

Code-health checks measure the exact staged content, whereas some linters inspect the working copy on disk (Ariki notes when this happens).

## Monorepos with many languages

Use `km impact --since-ref origin/main --affected` to list only the projects a diff reaches so you can filter test commands.

## My language is not scored by Kimün

Run `km loc` to see which languages Kimün reads. Unsupported files cannot fail health gates, while their linters, secret scans, and tests still run.

## My project already lints in pre-commit

Nothing to configure: at commit, Ariki inspects `.pre-commit-config.yaml`, lefthook, husky, lint-staged, and simple-git-hooks and skips duplicate tools automatically. Set `checks.skip_duplicates = false` if you want both to run.
