---
title: CLI commands
description: Complete reference for every Ariki subcommand.
---

| Command | Description |
|---|---|
| `ariki run --resource tests -- <program> [args]` | [Share test slots](#test-queue) |
| `ariki handoff --base <ref> [--json]` | Compare the Git revisions in a local CI report with your checkout. |
| `ariki guide [--task TASK] [--json]` | [Choose your next step](#choose-your-next-step) based on your task and Git status. |
| `ariki setup [--yes]` | Preview or install recommended tools for the languages in this repository |
| `ariki updates [off/daily/session] [--tools …]` | Inspect or set personal Homebrew upgrades. Use `ariki init --no-git-hooks` to preserve existing Git hooks. |
| `ariki init [--agents …] [--ci] [--no-git-hooks]` | Wire local Git hooks, agent hooks, `justfile`, `.ariki.toml`, and `.kimun.toml` · [Agent attribution](/docs/reference/configuration/#agent-attribution) |
| `ariki sync --check [--json]` | Compare existing registrations without writing files. |
| `ariki doctor` | Show installed tools, pinned stack versions, and repository hook wiring |
| `ariki doctor --hooks` | Inspect Git hooks without running them. Compare user and project profiles for Claude Code and Codex. Show recent calls. Repeat `--retired-hook PATH` for absolute user paths. `--fix` prompts before removing exact project duplicates. |
| `ariki doctor --hooks --codex-stream-stdin` | [Observe synchronous Codex hooks](/docs/troubleshooting/) · JSONL |
| `ariki doctor --hooks --codex-events-stdin` | [Diagnose hook failures](/docs/troubleshooting/) · JSON, 256 KiB |
| `ariki doctor --hooks --codex-inventory-stdin` | [Compare one current `hooks/list` entry](/docs/troubleshooting/#compare-a-codex-inventory) with local Codex hooks. Supply JSON on standard input (up to 256 KiB). This replaces the usual diagnostic for this run. |
| `ariki doctor --hooks --approve-commands ID` | Confirm reviewed external Git command settings in a terminal. Use the ID from the diagnostic. |
| `ariki doctor --hooks --forget-commands` | Remove this checkout’s approval. |
| `ariki check [--stage]` | Run the change gate (working tree) or stage gate (staged diff) now |
| `ariki push-check [--base REF]` | Run the push gate against a base ref |
| `ariki ci [--strict] [--json [--health-details]] [--signoff] [--fresh] [--policy FILE]` | Run local CI on `HEAD`; sign off `ariki/ci` on GitHub or enforce a team policy |
| `ariki policy --file FILE [--explain] [--base REF]` | Verify or run mandatory team checks from a pinned policy |
| `ariki wt new\|list\|sync\|clean` | Create, inspect, sync (including stacked branches), and clean Git worktrees |
| `ariki review [--base] [--tier] [--agents]` | Run risk-routed headless agentic code review |
| `ariki graph callers NAME [--json]` | Find candidate calls by name. [Check the search status](#check-a-caller-search). |
| `ariki graph impact [--base REF]` | Flag left-behind calls and broken imports after removing or re-signing symbols. Unknown Kimün codes preserve name matching |
| `ariki index [--background] [--status]` | Build or inspect ahead-of-time SCIP code indexes (`scip-go`, `scip-typescript`, `rust-analyzer`, etc.) |
| `ariki knowledge check [--against FILE] [--json]` | [Compare reference tables](#knowledge) |
| `ariki explain RULE [--json]` | Explain a rule without loading the project |
| `ariki guard [--json] "CMD"` | Test a shell command against guard rules |
| `ariki statusline [--install [--replace]]` | Print or install the Claude Code status line |
| `ariki statusline --config CLIENT` | Run `ariki statusline --config` with `claude`, `cursor`, `agy` or `codex` to print settings without editing your profile. Codex uses native fields. |
| `ariki stats [--current-checkout] [--days N] [--json]` | Inspect hook counts, latency, top firing rules, and session spend from local SQLite. [Filter by checkout](/docs/reference/data-and-privacy/#activity-in-one-checkout). |
| `ariki stats --checkout LABEL=PATH [--days N] [--json]` | Compare events, decisions and latency by alias. [Read the comparison](/docs/reference/data-and-privacy/#compare-checkouts). |
| `ariki stats --git-phases --checkout LABEL=PATH [--days N] [--until UNIX_SECONDS] [--json]` | Compare [Git hook results](/docs/reference/data-and-privacy/#git-hook-results) in one or more checkouts. `--until` sets the exclusive end of this report only. |
| `ariki otel` | Print OpenTelemetry export settings for Claude Code and Codex |
| `ariki hook AGENT EVENT`, `ariki git EVENT` | Internal entry points invoked by wired hooks |

## Choose your next step

The CLI suggests a step without running it. For every task, resolve any conflicts listed by `git status` first.

`ariki guide --task history --json` returns five fields. On a clean checkout with a commit, `schema` is `1`, `task` is `history`, `state` is `clean` and `action` is `checkout_stats`. Validate the schema version and use `action` to identify the recommendation. Display `advice` as text. Never parse it for commands or execute it.

| Task | What to review |
|---|---|
| `change` | The default for `ariki guide`. If you staged only part of a change, compare `git diff` and `git diff --cached`. |
| `resume` | Review pending edits first. On a clean checkout with a commit, identify a trusted local ref independently of the report. If unsure, confirm the target before continuing. [Compare an existing CI report](#resume-work-with-a-local-report) with `ariki handoff --base BASE < report.json`. This only compares revisions. If the report is missing, run `ariki ci --fresh --base BASE` in a trusted project. Replace `BASE` with the same ref in both commands and `report.json` with the report path. |
| `history` | Use `ariki stats --current-checkout` to limit history to this checkout. Unfiltered history can include other checkouts. |
| `hooks` | Inspect registrations with `ariki doctor --hooks`. Verify execution separately. |
| `impact` | If there are untracked files and nothing staged, start with `ariki check` even if tracked files also changed. If staged changes coexist with unstaged edits or untracked files, inspect `git status`, `git diff` and `git diff --cached`. Without `HEAD`, review the change first. After reviewing any mix, use `HEAD` as the baseline for pending tracked edits with `ariki graph impact`. For committed changes, replace `BASE` in `ariki graph impact --base BASE` with the target ref. |

### An example from Ariki itself

When reviewing [Ariki’s Git reporting change](https://github.com/ariki-tools/ariki/pull/107), how can you check which hooks recorded failures in this checkout? Run these commands from the Git root.

```sh
ariki guide --task history
ariki stats --current-checkout
ariki stats --git-phases --checkout demo=.
```

The second command summarizes local activity for this checkout. The third breaks down recorded results by hook and requires a public alias. A successful `pre-push` record cannot confirm that the server accepted a push.

[The stats test](https://github.com/ariki-tools/ariki/blob/main/tests/stats.rs) requires `ariki stats --git-phases --current-checkout` to fail without printing a report. [The guide tests](https://github.com/ariki-tools/ariki/blob/main/tests/guide.rs) check that the history task recommends the current checkout filter.

### Read a guide result

Use Guide in trusted projects. Git can run configured filters while inspecting files. Only the human-readable `change` task in a checkout loads `.ariki.toml` and displays setup hints and any `required_sast` reminder. JSON advice uses the task and Git state alone. It cannot establish whether project configuration is valid or required checks passed.

Check the exit code before reading JSON. Invalid arguments, missing Git, an unverifiable checkout path or a failed or unreadable Git status can produce a nonzero exit with no JSON report. Stop and inspect the diagnostic. A successful `outside` result means Ariki could not locate a Git root. Verify the directory and Git access before initializing anything.

| `state` | What Git showed |
|---|---|
| `outside` | No repository located |
| `empty` | No commit and no pending changes |
| `clean` | A commit and no pending changes |
| `working` | Unstaged or untracked changes only |
| `staged` | Staged changes only |
| `mixed` | Staged changes plus unstaged or untracked changes |
| `conflict` | Unresolved conflicts |

| `action` | Suggested next step |
|---|---|
| `open_project` | Locate the project folder |
| `resolve_conflicts` | Resolve conflicts first |
| `first_change` | Create the first project file |
| `check` | Review pending edits |
| `check_stage` | Review staged changes |
| `review_diff` | Compare staged and unstaged changes |
| `ci` | Check the latest commit in a trusted project |
| `compare_report` | Compare revisions or obtain fresh evidence against the chosen base |
| `checkout_stats` | Inspect this checkout’s history |
| `inspect_hooks` | Review hook registrations |
| `impact_head` | Inspect pending changes against `HEAD` |
| `impact_base` | Inspect committed changes against the intended base |

## Check a caller search

Before changing a function called `parse`, use ast-grep through Ariki to find possible callers. The first command shows matches for review. The second returns aggregates only.

```bash
ariki graph callers parse
ariki graph callers parse --json
```

Use the bare name, such as `parse` or `save!`. Qualified names like `Foo::parse`, setters like `value=` and expressions like `parse()` return `unavailable`. Ariki checks selected files for readable UTF-8. A successful batch cannot prove that the parser recognized every file or language feature.

Ariki matches by name (`evidence: "name_only"`). A call might use another library’s `parse` even if there is only one local definition. Check the import or receiver before editing.

In JSON (`schema_version: 1`), read `status` first. Compare `batches_completed` with `batches_total`. The fields `candidate_calls` and `matching_definitions` count possible calls and definitions with that name.

| Status | How to read the counts |
| --- | --- |
| `complete` | All batches of supported files selected through Git finished. Zero calls means the search found none. Comments such as `ast-grep-ignore` can suppress matches. Some files can fall outside the scan and runtime calls can escape detection. |
| `partial` | Only successful batches contribute to the counts. Treat them as lower bounds. Check permissions and UTF-8 encoding before retrying. |
| `unavailable` | Both counts are `null`. Check the name, Git access, file permissions, UTF-8 encoding and whether ast-grep is installed before retrying. |

With `partial` or `unavailable`, the command exits with a nonzero code. Keep the JSON output to explain the problem. If the report is missing or unreadable, treat the result as unknown.

## Check hooks after an upgrade

Run `ariki sync --check` after upgrading Ariki. It compares named Git hooks and project files for Claude Code, Codex, Cursor and Antigravity with the registrations the installed version expects.

Ariki checks only groups with at least one recognizable registration. If you removed every hook for a client, check that client separately. The check does not cover classic Git hooks, personal profiles, trust or execution. It installs nothing and grants no permissions. Use `ariki wt sync` to update branches.

For automation, use `ariki sync --check --json`. Schema 1 includes the installed version, the groups inspected in `checked`, missing registrations in `changes` and groups that require review in `unknown`.

Also read `not_detected`. If a whole group is absent, Ariki cannot tell whether you removed it or never installed it. An unreadable, malformed or linked file needs review even for another client. The Git check includes inherited and worktree settings. If evidence is incomplete, `unknown` takes precedence and `changes` retains missing registrations for groups with at least one recognizable registration, including custom agent handlers. For Git, at least one named hook must match exactly.

| Exit | Status | Next step |
| --- | --- | --- |
| 0 | `current` | The inspected registrations match. Read `checked` for scope. |
| 1 | `pending` | A registration is missing. Review its `id`, `path`, `scope`, `reason` and `next_action` before changing the project. |
| 2 | `unknown` | No registrations were recognizable or a group needs review. Inspect the checkout and run `ariki doctor --hooks`. |

If you see `git.ariki-index`, first check who manages the project's Git hooks. Keep any custom settings until you understand why they are there.

Run `ariki ci --fresh --json --health-details` to see results and timings for Git base selection, Kimün checks and progressive RuboCop checks. The optional `health_checks` field leaves the verdict unchanged. Omit `--health-details` when sharing reports with older Ariki versions.

## Test queue

When several sessions run tests at once, use `ariki run --resource tests -- cargo test` in each terminal. Replace `cargo test` with your program and arguments. The `--` separator is required. Ariki preserves the program's input, output and exit status without adding a shell.

The local queue is shared by one macOS or Linux account. Only explicit invocations participate. Existing hooks and ordinary test commands stay unchanged. Requests wait in arrival order. If CPU measurements are unavailable, the slot limit still applies. Avoid nesting queue invocations in the same process group.

These are the defaults. To change them, save all three settings in `~/.config/ariki/resources.toml` outside any checkout.

```toml
[resources.tests]
max_concurrent = 2
min_idle_percent = 35
max_wait_seconds = 780
```

These settings allow two simultaneous jobs. Starting a job requires a free slot and at least 35% idle CPU. Requests wait up to 13 minutes. Lowering the limit lets active jobs finish. Press Ctrl+C to cancel a wait.

Use a local home matching your OS account. Ariki stores the queue in `~/.ariki-resources`. If the database is missing inside that directory, check active processes before recovery. Never delete the directory to free slots. Supervision covers the process group. Descendants that leave it are outside its scope. If Ariki cannot confirm that workers have exited, it retains the slot.

Before launch, 125 indicates a queue or supervision problem, 126 means the program cannot execute and 127 means the program or its interpreter is missing. A launched program can return those codes itself.

When the leader exits first, Ariki returns the terminal and reports surviving workers. Ctrl+C stops waiting and leaves the slot for recovery.

Run interactive tests directly in a terminal. In a pipeline or when a parent such as `make` shares its process group, Ariki leaves the terminal with that group. In these shared cases, if terminal I/O suspends the test leader, Ariki ends the test group to avoid a stalled job. Ctrl+Z pauses the supervised job. Resume it with `fg` in a shell with job control.

## Resume work with a local report

When you switch sessions, check whether a report still covers your branch and its target. Choose a trusted local reference such as your PR target. Update it before comparing. Keep the report outside the checkout and save its path for the next session.

```sh
private_dir=$(mktemp -d) || exit 1
ariki ci --base origin/main --fresh --strict --json > "$private_dir/ci.json"
ariki handoff --base origin/main --json < "$private_dir/ci.json"
```

The first Ariki command runs checks. The second only compares revisions. It accepts a single schema 1 CI JSON report up to 256 KiB with at least one step. Omit `--json` when comparing to read the result in your terminal.

- **0** means both revisions match and the report claims success. Review cached steps and skipped checks.
- **1** means a revision changed or the matching report claims failure.
- **2** means there is insufficient evidence. Check for local edits, a missing ref, or an incomplete or invalid report.

Use a trusted checkout. The comparison cannot authenticate a report or verify tools, policy, approvals or deployment. Never use it to authorize a merge. Run fresh CI before making that decision.

## Knowledge

### Compare a guide with a reviewed reference

Suppose you maintain an error guide in several languages. Save this table in `reference.md` and copy the file to `guide.md`.

```md
| ID | Action | Explanation |
|---|---|---|
| cache.miss | retry | Try again. |
| E-2 | stop | Stop and ask for help. |
```

```sh
ariki knowledge check --against reference.md < guide.md
ariki knowledge check --against reference.md --json < guide.md
```

Change `stop` to `retry` in the last row of the guide. Ariki reports that line 4 differs from reference line 4. Check actual behavior before correcting the document. Translating only the explanation or reordering rows preserves the match.

- Choose a reviewed reference in a trusted directory. The file must be regular and cannot be a symlink. Ariki never discovers contracts automatically.
- Each input accepts up to 256 KiB of UTF-8. Use the first three-column table with outer pipes and one row per ID. Avoid HTML comments and code fences before the table. The first blank line ends the table.
- The first two fields are case-sensitive. Start with an ASCII letter or digit. Use up to 128 characters from ASCII letters, digits and `._:/+-`. IDs may use backticks and values may use bold. The third column requires text. Ariki does not assess its meaning.
- **0** means the entries match. **1** means the guide has a different value or a missing, repeated or unexpected ID. **2** means the evidence is incomplete, for example a repeated ID in the reference.
- In JSON, `scope` is `reference_table`. Use `line` for the guide and `reference_line` for the reference. Line numbers start at 1 and may be null for an absent row. The report includes up to 25 differences, `total_findings` and `truncated`. It omits source text, values and paths. For `incomplete`, check `source` and `reason`.

This optional check measures agreement between sources. Both documents could be wrong. It never runs examples or modifies configuration.

### Check Ariki guard rules without an external reference

Compare a local copy of the [guard table](https://ariki.tools/docs/reference/guard-rules/) with the installed Ariki catalog. Check each translation separately.

```sh
ariki knowledge check < rules.md
ariki knowledge check --json < rules.md
```

Send up to 256 KiB of UTF-8. Use a three-column table with a header and separator as in the reference. Start and end each row with `|`. Write a literal pipe in the description as `\|`. Include each rule once with its ID, decision (`ask`, `deny` or `allow`) and an example or description. If HTML comments or fenced examples precede the table, pipe just the table. The check stops at the first blank line after the separator.

- **0 · `pass`**. The decisions match. Have a person review the wording and examples.
- **1 · `mismatch`**. A rule is missing, repeated, unknown or has a different decision. For example, run `ariki explain guard.sudo` if that row says `deny` instead of `ask`.
- **2 · `incomplete`**. Ariki could not interpret the input. Check the format before drawing conclusions.

JSON schema 1 includes `status`, `reason`, `next_action`, the version and `findings`. Expect one finding per affected known rule and the first unknown rule without its name. Line numbers start at 1. This source comparison cannot verify rendered visibility or effective project policy. It never runs examples or activates automatic gates.

The reader looks for the first line starting with a pipe. It skips tables without outer pipes. Send an unindented table. Possible `reason` values are `decisions_match`, `rows_differ`, `stdin_required`, `unreadable_input`, `input_too_large`, `no_rows`, `unsupported_markup`, `invalid_header`, `invalid_row`.
