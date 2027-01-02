---
title: Changelog
description: Complete release history of Ariki from the first public release to the latest version.
---

All notable releases of Ariki, following [Keep a Changelog](https://keepachangelog.com) and [Semantic Versioning](https://semver.org). See also [`CHANGELOG.md`](https://github.com/ariki-tools/ariki/blob/main/CHANGELOG.md) and [GitHub Releases](https://github.com/ariki-tools/ariki/releases).

## 0.30.0 · Choose your next step by task

Use `ariki guide --task history` to find out how to review activity in this checkout. You can also resume work, inspect hooks or explore a change’s impact. Add `--json` for advice an agent can read without running the suggested command. [See the tasks](/docs/reference/commands/#choose-your-next-step).

`ariki guide` now checks untracked files and submodule changes even when Git settings normally hide them. This can change the suggested next step. Git ignore rules still apply.

Before using `ariki wt clean`, run `ariki wt clean --dry-run`. Cleanup keeps a checkout if Git warns during a file listing or if index flags such as `assume-unchanged` or `skip-worktree` can hide local changes. This includes sparse checkouts with skipped entries. Review those files separately. Ariki leaves the flags intact.

## 0.29.0 · Clean worktrees without losing local files

`ariki wt clean` now keeps a worktree when a process works inside it or when Git ignores files there that exist nowhere else, such as `.env` or a local database. The report names the process or the files. Folders that a tool rebuilds, such as `node_modules` and `target`, still go, and so do exact copies of files in the main checkout. Add names or paths with `worktree.also_regenerable`. If Ariki cannot list the processes or the ignored files, the worktree stays. [What clean keeps](/docs/guides/worktrees/#what-clean-keeps).

Cleanup rechecks the checkout before removal. Git can delete the branch only at the inspected commit. A later commit keeps the branch even if the folder is already gone. Neither preview nor cleanup prunes records of missing worktrees. A symbolic link cannot establish that an ignored file has another copy.

## 0.28.0 · Find which Git hooks recorded failures

Add `--git-phases` to `ariki stats --checkout LABEL=PATH` to group local results by Git hook. Use `--until` with a Unix timestamp to repeat a time window. The report reads existing events. Other stats reports stay unchanged. [Interpret the counts](/docs/reference/data-and-privacy/#git-hook-results).

## 0.27.0 · Check how much of a caller search ran

`ariki graph callers NAME` labels possible calls and warns about namesakes. Add `--json` for aggregate counts and batch status. Partial and unavailable searches exit with a nonzero code. Scripts should check the status before interpreting a zero. This change affects only the caller search. Graph impact, hooks and local history keep their existing behavior. [Read the results](/docs/reference/commands/#check-a-caller-search).

## 0.26.0 · Compare activity across selected checkouts

Repeat `--checkout LABEL=PATH` with `ariki stats` to see event counts, decisions and latency by alias. Use `--days` to choose a window and `--json` for structured output. The report omits paths, session IDs and costs. Choose aliases you can share. [Read the comparison](/docs/reference/data-and-privacy/#compare-checkouts).

## 0.25.1 · Find the lines that triggered the block

When the progressive check finds added lines inside a duplicate block, Ariki shows the file path, the full block range and the first overlap. [How to review the matches](/docs/reference/configuration/#progressive-duplication). The rules are unchanged.

## 0.25.0 · Inspect activity in one checkout

Run `ariki stats --current-checkout --days 7` to inspect one checkout, even if you have several copies of the same project. [Learn how to interpret the results](/docs/reference/data-and-privacy/#activity-in-one-checkout).

The [home page](/#dogfood) compares 30 Ariki releases. Explore the data, open each commit or reproduce the measurements with Kimün.

## 0.24.1 · When Stop resets its counter

Stop now resets its counter when it finds no differences from the session baseline among files with uncommitted changes. This can happen after a commit or after restoring files to `HEAD`. Later edits can trigger up to three consecutive blocks in the same session.

## 0.24.0 · Find the failing health check

Run `ariki ci --fresh --json --health-details` to see results and timings for Git base selection, Kimün checks and progressive RuboCop checks. The optional `health_checks` field leaves the verdict unchanged. Omit `--health-details` when sharing reports with older Ariki versions.

## 0.23.1 · Private local telemetry files

Run `ariki stats` to upgrade an existing local telemetry database. Ariki creates new databases with owner-only permissions (0600) and tightens eligible older databases in place. If storage is unsafe, hooks keep their decisions and history may be incomplete.

Hook and status line writes now wait up to 25 ms per SQLite busy wait. If a lock persists, Ariki skips the sample and keeps the original decision. The time limit applies to lock contention only. An absent sample cannot confirm whether a check ran.

## 0.23.0 · Check a CI report when resuming work

Use `ariki handoff --base origin/main` with a local CI report on stdin. A match only compares Git revisions. Run fresh checks before relying on the report.

## 0.22.0 · Choose language tools from project files

Review `ariki setup` before installing. Generic JSON and YAML alone no longer suggest Biome or Actionlint. Check the nearest package configuration and pins if a tool is absent. An incomplete plan exits nonzero. With `--yes`, Ariki can install tools for unaffected directories. Verify root lint separately.

## 0.21.0 · Read the configured timeout for each Codex hook

Use `ariki doctor --hooks --codex-inventory-stdin` to see each Ariki handler’s local timeout. Missing or invalid values appear as `unknown`. Check the client event before attributing a failure to a timeout.

## 0.20.0 · Check hooks after an upgrade

Use `ariki sync --check` to find missing hook registrations without changing the project. With `--json`, read `checked` and `not_detected` for scope. Exit 2 means the evidence is incomplete.

## 0.19.1 · Excluded files in Biome

Ariki reports when Biome 2 excludes an entire lint batch. Errors in included files still block the change. If no files were checked, missing or oversized inputs still block it too.

## 0.19.0 · Compare project tables

Run `ariki knowledge check --against reference.md < guide.md` to compare IDs and values across two tables. You can translate descriptions and reorder rows. [Compare project tables](https://ariki.tools/docs/reference/commands/#knowledge)

## 0.18.0 · Check the guard table

Run `ariki knowledge check < rules.md` to compare the first table with the installed guard decisions. Review the examples separately. [Check the guard table](https://ariki.tools/docs/reference/commands/#knowledge)

## 0.17.0 · Guard decisions

Use `ariki explain guard.extra-deny` to understand a block. `ariki guard --json "CMD"` evaluates a command without running it and suggests a next step without printing the project pattern. [Guard decisions](https://ariki.tools/docs/reference/guard-rules/)

Configuration errors can identify a line or setting without repeating source lines or rejected values.

## 0.16.1 · Git gate times

Git gates now record how long they took, so `ariki stats` shows real p50 and p95 times for `git:pre-commit`, `git:commit-msg` and `git:pre-push`. A push includes the time of its review. These rows used to hold 0. Runs recorded before the upgrade still count, but no longer lower the times.

## 0.16.0 · Agent attribution

By default, `ariki init` asks agents to omit automatic AI credits from commits and PR or MR descriptions. Human credits and sign-offs stay intact. [`agent_attribution`](https://ariki.tools/docs/reference/configuration/#agent-attribution)

## 0.15.1 · CI results and Git compatibility

Progressive complexity and maintainability checks now work on full clones with Git older than 2.45. Setting `remote.origin.promisor=false` alone no longer makes a full clone look partial. Ariki stops if a tree needed for a progressive snapshot is missing locally. In a partial clone, fetch the required objects before retrying.

`ariki ci` reports every unavailable scanner, even when another health check fails. The terminal and JSON reports keep both the failure and the missing tools. JSON schema 1 keeps the existing fields. Look up steps by name and status because additional diagnostic rows can shift later checks.

Local CI lists blank lint and test commands as `not_configured`. An explicit blank entry in `ci.steps` fails and identifies its position. Push and doctor also warn about missing tests for tracked `.sh` and `.bash` scripts. If a blank `ci.steps` entry fails, set a command or remove the entry.

## 0.15.0 · Local test queue

Share test slots across terminals and projects on macOS and Linux. Only commands you start with `ariki run --resource tests --` join the queue. [Configure the queue](https://ariki.tools/docs/reference/commands/#test-queue).

## 0.14.0 · Opt-in observation for Codex clients

The Node.js example fetches the hook inventory and pairs events from one Codex App Server thread. Client settings stay unchanged.

`progressive_duplication` now works in full clones with Git older than 2.45, such as 2.43 on Ubuntu 24.04. It used to fail with `Cannot read committed files`. A partial clone still needs Git 2.45, and Ariki now says so.

Shallow clones, the default checkout in GitHub Actions, no longer fail the documentation check or drop health and risk results. Ariki now reads Kimün results separately from its warnings. When Kimün reports an error alongside metrics, the gate shows the reason for the failure.

Local `ariki ci` no longer reuses a pass after the effective policy, `.kimun.toml` or tracked scanner metadata changes. Changes behind a stable shim can still require strict CI. Settings kept out of Git, such as an ignored `.ariki.toml`, could previously certify stricter rules. Expect one fresh run after upgrading.

A push that runs no tests now says so. When a repository has code and `test` under `[checks]` is empty, the push gate and `ariki doctor` name the setting and suggest a command if they detect one. The notice never fails the push. Documentation repositories stay quiet.

## 0.13.0 · Diagnose hook failures

Spot repeated commands in Claude Code and Codex. Distinguish failures from policy blocks in Codex events without running hooks.

When building a Codex App Server client, opt in to `ariki doctor --hooks --codex-stream-stdin` for diagnostics during a session. Your client supplies the events. Ariki cannot attach to an existing terminal or recover earlier failures.

## 0.12.0 · Progressive project health

Opt into score, complexity and maintainability checks independently to keep inherited debt from growing. CI and push checks use the merge base. The new checks require fresh measurements and are off by default.

## 0.11.0 · Hook diagnostics and installation

`ariki init` appends missing Ariki commands, preserves existing order, matchers and timeouts, and lists events with custom settings or duplicates for review. Before writing project files, it stops on invalid JSON, symbolic links at the hook settings file or its parent directory, or ambiguous commands such as `$HOME/bin/ariki hook codex stop`. Review the named file before retrying. An Ariki handler with the wrong nesting or a missing required type also stops installation.

Run `ariki doctor --hooks` for local registration and activity. To compare one current Codex inventory entry, pipe a single object from the `hooks/list` result’s `data` array into `ariki doctor --hooks --codex-inventory-stdin`. Keep the inventory private. When `command` is absent, `command unverified` limits the trust result to the listed position. A different command leaves discovery and trust unknown. Verify enforcement separately in the client.

## 0.10.0 · Progressive quality and verifiable CI

Projects with existing debt can prevent regressions while cleaning up gradually. Enable progressive checks per project. The default duplication ceiling stays at 5%.

With `progressive_duplication = true`, Ariki compares against the merge base and honors each snapshot’s `.gitignore`. Added lines in duplicate blocks fail even when the ratio falls. Independent Kimün limits still apply.

Use `ariki ci --strict --json` in automation. Strict CI and signoff require fresh results. When a tool is unavailable, local CI can return 0 with status `incomplete`. Strict mode exits 1 and Ariki refuses signoff. Review `skipped` for disabled or unconfigured checks.

Enable `progressive_lint = ["rubocop"]` under `[gate]` only in repositories with Ruby, Prism and RuboCop. Ariki matches each finding within its class and method. Excluded files and incomplete comparisons fail the check. The full project lint command still runs.

After upgrading, expect one fresh run because earlier cache entries expire. The commit status description now reports the number of checks passed.

Rust library migration for 0.10.0. Read `ci::Step::outcome` instead of the `ok` and `detail` fields. `Report` includes the resolved base. Use `ok()` for complete success and `failed()` for a measured failure.

## 0.8.1 · Impact analysis with Kimün

Ariki uses cause codes from Kimün 0.54 to identify which files Kimün analyzed when checking for calls to removed functions. Unknown codes keep name matching active. Earlier Kimün versions remain supported.

## 0.8.0 · Progressive duplication

Set `progressive_duplication = true` in `[gate]` to prevent inherited duplication from growing and block added lines in duplicate blocks on push and in `ariki ci`. Duplication limits in `.kimun.toml` still apply.

## 0.7.3 · Review Git hooks before installation

Run `ariki doctor --hooks` to review Git hook commands and files without executing them. If you see a warning, check the source before installing. Ariki preserves existing hook files.

Ariki checks each directory in the hook path for symbolic links. If you recognize a local Git setup such as Git LFS, review all its commands first. Use `ariki doctor --hooks --approve-commands ID` in your terminal to approve those exact settings for this checkout. Revoke with `ariki doctor --hooks --forget-commands`. An ID is offered only if every detected command matches a recognized Git LFS filter, plain ssh or plain gpg. The shell guard blocks direct approval requests when the agent client forwards them to Ariki.

Ariki repeats the static check at agent session start and before the Stop gate. A warning pauses startup tasks, including scheduled updates. Review the hooks in isolation and start a new session after resolving the warning. This cannot prevent Git or another tool from running hooks independently.

On Git older than 2.54, Ariki only creates new files in Git's default hooks directory. If another manager uses a custom directory, use Git 2.54 or newer to keep it and register hooks by name.

## 0.7.2 · See which hooks ran

Run `ariki doctor --hooks` to compare user and project hooks for Claude Code and Codex. Recent calls stay visible even when the project file is missing.

## 0.7.1 · Choose a status line for your CLI

Run `ariki statusline --config` with `claude`, `cursor`, `agy` or `codex` to print settings without editing your profile. Codex uses native fields.

## 0.7.0 · Diagnose agent hooks

Run `ariki doctor --hooks` to check registrations, simulate a policy decision for four clients and see which hooks actually reached Ariki in this checkout.

## 0.6.0 · Optional updates and project setup

Choose whether Homebrew upgrades Ariki and Kimün on every session start, once a day or never. Updates are opt-in. Setup discovers languages after installing Kimün and can leave existing Git hooks alone.

## 0.5.2 · reliable Git queries in restricted environments

### Fixed
- Git warnings could hide a broken import or make a clean checkout look dirty in a sandbox. Ariki now reads paths and status separately from diagnostics for `ariki guide`, local CI, required security scans and staged documentation checks.
- Ariki discards a failed or incomplete batch of file hashes instead of treating files as deleted. [Diagnose Git warnings](/docs/troubleshooting/).

### Website
- Browse the new documentation by task, look up [commands](/docs/reference/commands/) and read [why the project is called Ariki](/name/).

## 0.5.1 · more precise code graph notices

### Fixed
- `ariki graph impact` keeps name-based results for files where Kimün could not parse functions. An identically named function in another file can no longer hide a removal.
- When Kimün reports that a deleted file is still imported, Ariki lists the deleted path and the files that still depend on it ([PR #24](https://github.com/ariki-tools/ariki/pull/24)).

### Website
- Published the bilingual 49-commit code-health chart with downloadable CSV measurements.
- Added bilingual assistant guides (`llms.txt`) and offline Pages validation before deployment.

## 0.5.0 · guided checks and shared policies

### Getting started
- Added opt-in `gate.stale_docs = true` to flag code changes that leave linked guides untouched.
- Added `ariki guide` to suggest one next step based on Git state without installing anything.
- Added `ariki policy` and `ariki ci --policy` for pinned, mandatory team checks stored outside the checkout.

### Upgrading
- Push checks now evaluate changed files by default (`gate.push_scope = "changed"`). Set `push_scope = "project"` under `[gate]` to compare the whole project score.
- After an agent edits a file, Ariki runs the project formatter automatically (`hooks.format = false` disables it).

### Gates & tooling
- **Auto-formatting on edit:** runs ruff/black, rustfmt, gofmt, prettier, or biome immediately after agent edits so no model tokens are spent on formatting.
- **Stack profiles:** runs golangci-lint, squawk, zizmor, typos, buf, and shfmt on touched files when configured or pinned in mise (via `mise x`).
- **Push-tier security & dependencies:** runs opengrep/semgrep, trivy (refusing compromised 0.69.4–0.69.6), osv-scanner, and cargo-deny when chosen by the repository.
- **Code graph & SCIP indexes:** queries `km impact` first and falls back to ast-grep; added `ariki index` for ahead-of-time SCIP indexing (`scip-go`, `scip-dart`, `scip-typescript`, `scip-python`, `rust-analyzer`).
- **Fixes:** fixed `gofmt -l` commit detection and changed-file push scoring so deleting high-scoring code never fails a push.

## 0.4.1 · lean CI, JS runner from the lockfile

### Fixed
- JavaScript projects now run scripts with the package manager indicated by their lockfile (bun, pnpm, yarn, or npm).
- Generated CI workflow (`ariki init --ci`) updated to `actions/checkout` v7 with leaner steps.

## 0.4.0 · rules for agent mistakes

### Gates
- Added ast-grep rules for common agent mistakes missed by linters on added lines: focused/skipped tests (`.only`), empty catches / `except: pass`, `_ = err`, debugger calls (`debugger`, `dbg!`, `breakpoint()`, `binding.pry`), and `todo!()` / `"not implemented"` stubs across TypeScript, JavaScript, Rust, Python, Go, and Ruby. Project `sgconfig.yml` rules also run.

### Fixed
- `ariki wt sync` no longer refuses to fast-forward because of an untracked file.
- Missing linters or unset version-manager shims report a note instead of failing a check.

## 0.3.0 · first public release

### Gates & workflow
- Introduced tiered feedback for coding agents and Git: edit, change (Stop hook), stage (`git commit`), push (`git push`), risk-routed agentic review, and local CI (`ariki ci` with `--signoff`).
- Added `ariki wt new|list|sync|clean` with protected `main`, safe history handling, and stacked branches.
- Added `justfile` scaffolding and ecosystem task detection (`ariki init`, `ariki setup`, `ariki doctor`).
- Skips duplicate linters already executed by pre-commit, lefthook, husky, lint-staged, or simple-git-hooks.

### Security & agents
- Moved Git hooks into each clone’s local `.git/config` (versions 0.1–0.2, never published, used a versioned `include.path`; `ariki init` migrates it away and `ariki doctor` warns on repo includes).
- Shipped adapters for Claude Code, Codex, Antigravity, and Cursor, plus shell guard rules, Claude Code status line, and local SQLite telemetry (`ariki stats`).
