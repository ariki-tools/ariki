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

Add `--json` for the same fields as `ariki stats --json`. Omit `--current-checkout` to include all local history for the selected period.

Ariki matches the stored root path exactly before counting events and rules, measuring latency and adding up session spend. Another clone or linked worktree has a different path, even if it has the same name. Rows without a matching path stay out. If Ariki cannot determine the Git root, the filtered command fails without displaying global history.

- Moving a checkout leaves its earlier history under the old path. Reusing a path can include earlier activity there.
- Session spend follows each session’s recorded path and last update time. A session that changed directories may include work on other projects.
- Several blocks may be retries of one action. An empty report cannot prove that hooks never ran.

## Git command approvals

[Approving local Git commands](/docs/troubleshooting/#reviewing-a-git-lfs-warning) writes one file per checkout in `~/.ariki-command-approvals/`. The file holds a SHA-256 fingerprint, with no command text, URLs or project paths. Ariki ignores approvals if that directory is a link, belongs to another user or is accessible to group or others. `ariki doctor --hooks --forget-commands` removes the current checkout's file.

## Website analytics

This website uses Cloudflare Web Analytics to measure visits and page load times via `/cdn-cgi/rum`. The website script never reads local CLI logs. See [what Cloudflare collects](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
