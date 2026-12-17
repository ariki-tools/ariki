---
title: Local CI & tasks
description: Run the full CI locally on HEAD with ariki ci, sign off commits on GitHub, and standardize commands with justfile.
---

`ariki ci` (or `just ci`) runs the push-tier health gates, secret scanning, `just lint`, `just test`, and any `[ci] steps` in parallel on `HEAD`.

```bash
ariki ci                   # run local CI on HEAD (reuses cached tree result when clean)
ariki ci --fresh           # force a fresh run after tool or dependency updates
ariki ci --signoff         # set the ariki/ci commit status on GitHub via gh
```

## How local CI works

- **HEAD only:** Uncommitted changes are refused so what passes and gets signed off is strictly the commit.
- **Cached by tree:** Results can be reused for the same Git tree and base. Gitleaks still scans the commit range even on a cache hit.
- **GitHub signoff:** Requires `gh` and a pushed `HEAD`. Branch protection can require `ariki/ci`, keeping hosted CI focused on DCO, release builds, and external contributors.

## Project tasks with `just`

Each repository defines what its tasks mean in a `justfile`. Ariki and agents call `just lint`, `just test`, and `just fmt` instead of guessing ecosystem commands:

- `ariki init` generates a `justfile` for the detected ecosystem (Rust, Rails, Node, Python with uv, Go, Elixir) if none exists.
- An existing `justfile` is only read; `ariki init` notes any recipes it lacks.
- The agent session briefing lists your recipes so agents use them directly.
