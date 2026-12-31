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

Run `ariki ci --strict --json` in a clean, trusted checkout. If Kimün is missing
or secret scanning is enabled and Gitleaks is missing, the step is `unavailable`.
With no other failures the report is `incomplete`. Local CI keeps exit code 0 in
that case. With `--strict` it exits 1 and `--signoff` always refuses incomplete
reports. A successful project task attests only to its exit code.

Strict CI and signoff run fresh checks. An unavailable scanner for an applicable check makes health incomplete. JSON lists disabled or unconfigured checks in `skipped`. Inspect that list to verify the intended scope.

JSON schema 1 includes `base`, `head`, `status`, `policy` and `steps`. A policy rejection
before planning emits `failed` with empty steps. The range fields are null when unknown. Each step gives its `name`,
`status` (`passed`, `failed` or `unavailable`), missing `tool`, seconds and `cached`.
Cached durations come from the original run. Extra tasks use `ci.steps[0]` and
subsequent indices to omit shell commands and logs. Failure takes precedence over
missing tools. For setup errors check the exit code and stderr. Check the project
test runner separately for skipped tests.

Read every step with status `unavailable` to find all missing tools. If
Kimün fails and Trivy cannot scan, `health` stays `failed` and
`health.trivy` reports `unavailable`. Without a failure, `health` names
the first unavailable tool. Each remaining tool gets its own row. These
rows have zero seconds because `health` includes the full duration.
Look up steps by name and status. Project task indices stay the same.

## How local CI works

- **Policy checks.** With `--policy`, Ariki runs fresh checks against the commit that passed the policy. If HEAD has moved before those checks start, Ariki stops before running project commands.
- **HEAD only:** Uncommitted changes are refused so what passes and gets signed off is strictly the commit.
- **Cache.** Ariki can reuse a complete pass for the same Git tree, base, ordered steps, settings and installed scanners. Gitleaks still scans the commit range on a cache hit. An incomplete run saves no new pass, so lint and tests may run again. Before reporting success, CI checks the working tree, `.ariki.toml`, `.kimun.toml` and scanner metadata again. Changes require a fresh run. If a check failed, CI keeps its diagnostic. On Unix the cache tracks changes to executable permissions and file identity across the scanner search path. It cannot detect every change behind a shim. Use strict CI for a fresh run.
- **GitHub signoff:** Requires `gh` and a pushed `HEAD`. Branch protection can require `ariki/ci`, keeping hosted CI focused on DCO, release builds, and external contributors.

## Project tasks with `just`

Each repository defines what its tasks mean in a `justfile`. Ariki and agents call `just lint`, `just test`, and `just fmt` instead of guessing ecosystem commands:

- `ariki init` generates a `justfile` for the detected ecosystem (Rust, Rails, Node, Python with uv, Go, Elixir) if none exists.
- An existing `justfile` is only read; `ariki init` notes any recipes it lacks.
- The agent session briefing lists your recipes so agents use them directly.

## Find the failing health check

Run `ariki ci --fresh --json --health-details` to see results and timings for Git base selection, Kimün checks and progressive RuboCop checks. The optional `health_checks` field leaves the verdict unchanged. Omit `--health-details` when sharing reports with older Ariki versions.

Each row includes `provider`, `check`, `status` and elapsed `duration_ms`. If `progressive_lint` failed and `score` passed, start with the RuboCop findings. A failure can also mean a setup or tool error. These rows do not establish the cause or tool version.

The `health` time already includes these checks. Do not add the durations again. Rows cover applicable Kimün score, duplication, infrastructure, documentation references and context checks, progressive file checks and progressive Ruby lint. Reused checks produce no fresh rows. An empty list cannot prove coverage. Read `steps`, `skipped` and the overall status. A policy rejection before CI produces no details.

A row describes a gate execution. For example, `progressive_files` can compare two trees even when no changed function needs a fix. When Kimün needs a common ancestor for progressive checks, look for the Git row `comparison_base`. If it fails, fetch the target branch and enough history to resolve a single common ancestor. CI fails and omits Kimün rows measured against the fallback target. Advisory impact analysis is outside these timings.
