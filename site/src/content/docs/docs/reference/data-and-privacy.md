---
title: Data & privacy
description: What Ariki stores locally, how OpenTelemetry works, and what this website collects.
---

## Local CLI telemetry

Every hook, gate, and review decision is logged to a local SQLite database at `~/.local/share/ariki/ariki.db`. Nothing leaves your machine unless you explicitly configure an exporter or external reviewer.

- Recent agent and Git events omit raw shell commands and Git failure messages from SQLite, while retaining repository paths, session IDs, timings, and rule identifiers.
- Protect `~/.local/share/ariki/ariki.db` and inspect settings before sharing logs.
- External reviewers, project commands, and OTel exporters may transmit data to external services you configure.

```bash
ariki stats --days 30
ariki stats --json | jq '.rules'
sqlite3 ~/.local/share/ariki/ariki.db "select rule, count(*) from events group by rule"
```

To export agent telemetry to an OpenTelemetry backend (Langfuse, Grafana, Honeycomb, etc.), run `ariki otel` to print the configuration for Claude Code and Codex.

## Git command approvals

[Approving local Git commands](/docs/troubleshooting/#reviewing-a-git-lfs-warning) writes one file per checkout in `~/.ariki-command-approvals/`. The file holds a SHA-256 fingerprint, with no command text, URLs or project paths. Ariki ignores approvals if that directory is a link, belongs to another user or is accessible to group or others. `ariki doctor --hooks --forget-commands` removes the current checkout's file.

## Website analytics

This website uses Cloudflare Web Analytics to measure visits and page load times via `/cdn-cgi/rum`. The website script never reads local CLI logs. See [what Cloudflare collects](https://developers.cloudflare.com/web-analytics/data-metrics/data-origin-and-collection/).
