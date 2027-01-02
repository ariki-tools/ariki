---
title: Data & privacy
description: What Ariki stores locally, how OpenTelemetry works, and what this website collects.
---

## Local CLI telemetry

Ariki stores local events in `~/.local/share/ariki/ariki.db` by default. To stop recording events for a project, set `enabled = false` in the `[telemetry]` section of `.ariki.toml`.

### Protect your history

Run `ariki stats` to upgrade an existing local telemetry database. Ariki creates new databases with owner-only permissions (0600) and tightens eligible older databases in place. If storage is unsafe, hooks keep their decisions and history may be incomplete.

On macOS and Linux, use an absolute path outside your checkout. If you set `ARIKI_DATA_DIR`, choose a directory you own without links or write access for others. Ariki creates new directories with mode 0700. POSIX modes cannot guarantee private access through ACLs or backups.

The upgrade preserves rows in recognized databases with mode 0644, 0640 or 0604. The activity lookup in `ariki doctor --hooks` leaves permissions unchanged. If history is missing, run `ariki stats` and check ownership, links and permissions on the database and its companion files. Keep SQLite files intact.

The first write can also upgrade permissions. Ariki checks for the expected schema, a single link and ownership by your user. If a journal, WAL or SHM file has broad permissions, close processes using Ariki and inspect those files before retrying. Ariki leaves their permissions unchanged.

Hook and status line writes now wait up to 25 ms per SQLite busy wait. If a lock persists, Ariki skips the sample and keeps the original decision. The time limit applies to lock contention only. An absent sample cannot confirm whether a check ran.

- Recent agent and Git events omit raw shell commands and Git failure messages from SQLite, while retaining repository paths, session IDs, timings, and rule identifiers.
- Protect `~/.local/share/ariki/ariki.db` and inspect settings before sharing logs.
- External reviewers, project commands, and OTel exporters may transmit data to external services you configure.

```bash
ariki stats --days 30
ariki stats --json | jq '.rules'
sqlite3 ~/.local/share/ariki/ariki.db "select rule, count(*) from events group by rule"
```

To export agent telemetry to an OpenTelemetry backend (Langfuse, Grafana, Honeycomb, etc.), run `ariki otel` to print the configuration for Claude Code and Codex.

### Activity in one checkout

Run this from any directory in your Git worktree.

```bash
ariki stats --current-checkout --days 7
```

Add `--json` for the same fields as `ariki stats --json`. Omit both checkout filters to include all local history for the selected period.

Ariki matches the stored root path exactly before counting events and rules, measuring latency and adding up session spend. Another clone or linked worktree has a different path, even if it has the same name. Rows without a matching path stay out. If Ariki cannot determine the Git root, the filtered command fails without displaying global history.

- Moving a checkout leaves its earlier history under the old path. Reusing a path can include earlier activity there.
- Session spend follows each session’s recorded path and last update time. A session that changed directories may include work on other projects.
- Several blocks may be retries of one action. An empty report cannot prove that hooks never ran.

### Compare checkouts

To review latency across two checkouts, run this from the first Git root. Replace `../sample` with the second root.

```bash
ariki stats --checkout first=. --checkout second=../sample --days 7 --json
```

Use one or more `--checkout LABEL=PATH` flags without `--current-checkout`. Omit `--json` for a text summary. The default window is seven days. Each absolute or relative UTF-8 path must point to an existing Git checkout root. Two paths that resolve to the same root count as a duplicate. Use distinct roots and aliases. Each alias starts with an ASCII letter and can contain up to 32 bytes in total. After the first letter, use ASCII letters, digits, `_` or `-`. Choose public aliases. The report includes them and omits paths, session IDs and costs.

JSON contains `schema_version` (1), `days` and a `checkouts` list. For each `alias`, compare total `events`, the source breakdown (`git_events`, `agent_events`, `other_events`) and counts under `decisions` (`allow`, `ask`, `deny`, `block`, `ok`, `fail`, `skip`, `gave_up`, `other`).

Under `duration_ms`, check `n` first. Only positive whole milliseconds count. The 50th and 95th percentiles (`p50`, `p95`) are `null` without valid samples. A few slow events can give a small checkout sample a high p95. Check sample size and event mix before investigating a difference.

If the database is missing, the command returns a storage error without creating it. An existing database with no matching rows yields zero events. Empty history cannot establish lack of use. Ariki matches paths. A rename can split history and reusing a path can include earlier activity.

The `--checkout` comparison requires Ariki’s rollback journal format. It rejects databases in write-ahead logging (WAL) mode because even a read can create SQLite companion files (`-wal` and `-shm`). Keep these files intact. Check which database Ariki is using before retrying.

To investigate a relationship, run `ariki graph callers NAME` in each checkout and inspect the calls. Use `ariki graph impact --base REF` to examine a change against a Git revision. The activity report does not automatically connect symbols or repositories.

### Git hook results

Did the failures appear when checking the commit message or before a push? From a Git root, run this command and look for `fail` under each hook.

```bash
ariki stats --git-phases --checkout first=. --days 7 --json
```

Omit `--json` for text. Repeat `--checkout` to compare roots using the same public alias rules as above. Ariki reads existing local events whose agent is `git`. Running `ariki push-check` directly adds no event to this report.

To repeat a window, pass the returned `until` to `--until`. It accepts an integer Unix timestamp in seconds from 0 to 253402300799. The default is the current whole second. `--days` takes a positive integer and defaults to 7. The window includes `since` and excludes `until`. For the preceding week, use the first week’s `since` as the next `--until`.

JSON includes `schema_version` (1), `since`, `until`, `days` and `checkouts`. Each entry has an `alias`, a total `git_events` and four groups under `git_by_event`:

- `pre-commit`, `commit-msg` and `pre-push` count their respective hooks.
- `other` covers the remaining Git events.
- Each group counts `ok`, `fail` and `unknown`. Keep unrecognized results separate when comparing failures.

Two failures can be retries of one action. Check the original diagnostic for the cause and verify in Git whether the commit or push completed. Zero means no matching records in this window.

## Git command approvals

[Approving local Git commands](/docs/troubleshooting/#reviewing-a-git-lfs-warning) writes one file per checkout in `~/.ariki-command-approvals/`. The file holds a SHA-256 fingerprint, with no command text, URLs or project paths. Ariki ignores approvals if that directory is a link, belongs to another user or is accessible to group or others. `ariki doctor --hooks --forget-commands` removes the current checkout's file.

## Website analytics

This website uses Cloudflare Web Analytics to measure visits and page load times via `/cdn-cgi/rum`. The website script never reads local CLI logs. See [what Cloudflare collects](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
