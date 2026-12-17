---
title: Keep docs in sync
description: Detect stale guides alongside code changes with gate.stale_docs.
---

Code grows quickly while documentation quietly drifts out of date. Enable `stale_docs = true` under `[gate]` in `.ariki.toml` to flag changes that touch documented code without updating the linked guide.

## Link a guide to code

Add YAML frontmatter at the top of any Markdown guide:

```yaml
---
covers:
  - src/calculator.rs
---
```

Kimün also recognizes Markdown links and path references. Historical correlations alone never block a change.

## Daily workflow

1. Edit `src/calculator.rs` and run `ariki check`.
2. Update the flagged guide so its examples and instructions match the new behavior.
3. Stage both files and run `ariki check --stage`.

## Scope details

- **Stop hook:** Filters findings to files touched in the current session.
- **Commit gate:** Uses the staged diff and requires tracked Markdown and `.kimun.toml` to have no unstaged edits.
- **Push & local CI:** Compares committed `HEAD` against the base branch.
- **Older backlog:** Run `km docs stale` to inspect existing documentation debt separately.
