---
title: Feedback tiers
description: Narrowest and fastest checks run first so quality stays high without slowing down your workflow.
---

Ariki organizes checks into tiers so you get instant feedback while editing and thorough verification before sharing.

| Tier | When | What runs | Typical time |
|---|---|---|---|
| **0 · edit** | Agent writes a file | Project formatter (no tokens spent), language linters, cognitive complexity > 15, ast-grep rules on added lines | ~25 ms + linter |
| **1 · change** | Agent stops (Stop hook) | Session changes vs HEAD: linters, secrets, per-file/per-function health, and left-behind callers (code graph) | < 1 s |
| **1 · stage** | `git commit` | **Only the stage**, vs HEAD | < 1 s |
| **2 · push** | `git push` | Changed files vs push base, floor grade, duplication, infra smells, dead doc links, context budget, impact, and your lint/test commands | seconds |
| **3 · review** | Push (when risk warrants) | Headless agentic review: none, one fast model, or a parallel panel of vendors | 0 – minutes |
| **4 · CI** | `ariki ci` | Push checks and tests in parallel on HEAD, cached by tree; `--signoff` marks GitHub | seconds |

## When the Stop counter resets

Ariki can block three consecutive attempts to finish a session if the changes still fail checks. On the fourth attempt, the agent can finish with issues outstanding. Keep independent CI checks. Warnings about Git hooks have a separate counter.

Stop compares only files that still have uncommitted changes, including untracked files that Git does not ignore, against the session baseline. If it finds no differences, it resets the counter. Later edits in the same session can trigger up to three more blocks.

A commit or restoring files to `HEAD` can leave nothing to compare, even if the session began with uncommitted changes. A reset does not prove that the original files were restored or that checks passed.

## How the stage gate judges files

At commit time, Ariki compares staged files against their previous version in `HEAD`:

- A **modified file** fails if it regresses by more than `commit_tolerance` and ends below the project score.
- A **new file** fails if it falls below the project score by more than `commit_tolerance`.
- A **function** fails if it crosses `cognitive_max` (default `15`) or grows while already above it.

:::caution[Partial staging]
Health checks measure exact staged content, while some linters read the working file on disk. Review both `git diff` and `git diff --cached` when staging only part of a file.

With `progressive_lint = ["rubocop"]`, Ariki sends the staged content to RuboCop even if you have made further edits in your working copy.
:::

## Code graph notices

When a function or module is removed or re-signed, `ariki graph impact` flags callers and imports that may need updating. Treat each match as a lead to confirm with a test.
