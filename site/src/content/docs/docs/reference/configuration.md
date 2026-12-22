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

## Progressive lint for Ruby

Set `progressive_lint = ["rubocop"]` under `[gate]` to improve Ruby code without fixing every existing finding in the file. Ariki blocks new violations and worsening metrics. The default is `[]`.

For example, reducing a method's complexity from 15 to 12 with a limit of 10 counts as progress. Increasing it to 16 or adding a second method with complexity 12 still fails. Removing one violation cannot offset a different one.

Install RuboCop and update every Ariki client before opting in. With linters enabled, Ariki checks changed `.rb` files under the same current rules and respects RuboCop exclusions. Edit and stop checks compare the working file with HEAD. `ariki check --stage` compares the Git index with HEAD. Push and `ariki ci` compare HEAD with the common ancestor of HEAD and the supplied base. Project lint commands still run in full.

Each inherited finding can match once. The path, rule, severity, column, source line text and message must match. Ariki recognizes lower numeric metrics, shorter parameter lists on a unique method header and shifted line references in alignment and duplicate method findings. New and renamed files start without a baseline. Syntax errors, missing RuboCop and invalid reports fail the check.

Ariki runs up to four RuboCop processes at once. The time budget is 40 seconds at edit time, 120 seconds at stop and commit and 600 seconds for push and CI. An incomplete check fails.

## Progressive duplication

Set `progressive_duplication = true` in `[gate]` to prevent inherited duplication from growing and block added lines in duplicate blocks on push and in `ariki ci`.

The default ceiling remains 5%. Above the `[gate]` `max_dup_ratio`, the percentage must hold steady or fall against a base distinct from HEAD. Even below the ceiling, Ariki blocks added lines that overlap duplicate blocks, including edits within existing blocks and renamed files. Ariki identifies added lines from the common ancestor of HEAD and the base, including local worktree changes on push. Use `ariki ci --base origin/main` with a trusted, available base. Upgrade all clients before enabling this option. An incomplete measurement blocks the operation.

With this option on, duplication limits in `.kimun.toml` apply too, including its `[dups]` `max_dup_ratio`. With it off, the push passes `--max-dup-ratio` from `.ariki.toml`, which overrides that percentage. `ariki init` can create `.kimun.toml` through `km init`, so check the limit there before enabling the option. If Kimün rejects a measurement, run `km dups --show-all --format json` to see why. For example, a steady 8% can pass Ariki’s progressive check and still exceed an independent 2% Kimün limit.

The GitHub workflow written by `ariki init --ci` does not read this option. It runs `km dups --max-dup-ratio 5.0`, fails on debt above 5% and does not block added lines. Change that step before enabling the option.
