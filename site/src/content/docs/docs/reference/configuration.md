---
title: Configuration
description: Configure Ariki thresholds, linters, SAST scanners, guard rules, and review agents in .ariki.toml.
---

`.ariki.toml` holds only what you override; every key and default lives in [`templates/ariki.toml`](https://github.com/ariki-tools/ariki/blob/main/templates/ariki.toml). Unknown keys fail fast so a typo never silently disables a gate.

## Example `.ariki.toml`

```toml
[gate]
fail_below = "A-"            # minimum project grade on push
cognitive_max = 12           # stricter than the default 15
stale_docs = true            # flag code changes without linked doc updates
push_scope = "changed"       # or "project" to compare whole-project score

[commit]
signoff = true               # require Developer Certificate of Origin (git commit -s)

[checks]
lint = "cargo clippy --all-targets -- -D warnings"
test = "cargo test --quiet"
# required_sast = "opengrep" # or "semgrep" with committed rules file at repo root

[guard]
extra_deny = ["terraform\\s+destroy", "kubectl\\s+delete\\s+ns"]

[review]
agents = ["claude", "codex"]
models.codex = { deep = "gpt-6" }
```

## Requiring a SAST scanner

Set `required_sast = "opengrep"` or `required_sast = "semgrep"` under `[checks]` and commit `.opengrep.yml` or `.semgrep.yml` at the repository root. With a required scanner configured, `ariki push-check`, the pre-push hook, and `ariki ci` scan from a clean checkout and block on missing tools, missing rules, errors, or findings.

## Progressive duplication

Set `progressive_duplication = true` in `[gate]` to prevent inherited duplication from growing and block added lines in duplicate blocks on push and in `ariki ci`.

The default ceiling remains 5%. Above `max_dup_ratio`, the percentage must hold steady or fall against a base distinct from HEAD. Even below the ceiling, Ariki blocks added lines that overlap duplicate blocks, including edits within existing blocks and renamed files. Use `ariki ci --base origin/main` with a trusted, available base. Upgrade all clients before enabling this option. An incomplete measurement blocks the operation.

Duplication limits in `.kimun.toml` still apply. If Kimün rejects a measurement, run `km dups --show-all --format json` to see why. For example, a steady 8% can pass Ariki’s progressive check and still exceed an independent 2% Kimün limit.
