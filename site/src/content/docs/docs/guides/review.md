---
title: Risk-based review
description: Spend review tokens only where static analysis is blind, routed by a 0–100 diff risk score.
---

`ariki review` (and the pre-push hook when `review.mode = "auto"`) scores the diff from `0` to `100` before invoking any model:

- **Size & spread:** 1 point per 20 changed lines (up to 30); 1.5 points per file (up to 15).
- **Sensitive paths & lockfiles:** +25 for auth, crypto, secrets, migrations, infra, CI, or payments; +10 for changed lockfiles.
- **Impact & health drop:** +3 per untested caller (`km impact`, up to 15); +2 per left-behind call (`ariki graph impact`, up to 15); +5 per code-health point lost (up to 15).

## Routing tiers

| Risk score | Action |
|---|---|
| `< risk_fast` (25) | Static gates only — zero tokens spent |
| `< risk_deep` (60) | One configured agent with its fast model |
| `≥ risk_deep` (60) | Every configured agent (`claude`, `codex`, `agy`, `cursor`) in parallel with deep models |

Each reviewer runs headless and read-only with the same prompt. Findings at or above `block_on` (default `critical`) block the push. Full reports are saved under `.git/ariki/reviews/`.

```bash
ariki review --base origin/main
ariki review --tier panel --agents claude,codex
```
