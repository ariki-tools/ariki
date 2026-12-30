---
title: Troubleshooting
description: Common issues with Git hooks, agent trust, partial staging, monorepos, and duplicate linters.
---

## Review Git hooks before installation

For an unfamiliar project, use an isolated environment without credentials or personal profiles. Use trusted copies of Git and Ariki. Review the files before the first checkout and before enabling editor tasks or installing dependencies. Git can run a hook before Ariki starts.

`ariki doctor --hooks` reviews configured Git hook commands and executable files for known events such as `post-checkout` and `pre-commit` in the directory resolved by Git. It also notes automation locations such as `.husky`, `.githooks` and `.vscode/tasks.json`. Their presence alone does not establish that they are active.

Ariki repeats the static check at agent session start and, when the Stop gate is enabled, before it. A warning, or a review that cannot complete, pauses startup tasks, including scheduled updates. At Stop it blocks the session up to three times in a row, then lets it end. Review the hooks in isolation and start a new session after resolving the warning. This cannot prevent Git or another tool from running hooks independently.

Ariki also flags repository and worktree settings for external file monitors, SSH commands, filters, diff and merge drivers, signing programs and credential helpers, unless you have [approved that exact combination](#reviewing-a-git-lfs-warning) for this checkout. On a warning, the Stop check reports that it could not assess the edits. Those blocks are counted separately from the Stop gate's own retries, so a warning never uses up the retries meant for code defects. Restart after review and run `ariki check` on outstanding changes.

References to download tools such as curl or wget require review, even in comments. Other warnings include linked or unreadable hook files, files over 256 KiB, and Ariki registrations that are changed, disabled, duplicated or incomplete. While a warning is active, `ariki init` stops with an error before it writes project files or agent hooks (`ariki init --no-git-hooks` skips this review), and `ariki doctor --hooks --fix` does not repair. `ariki doctor --hooks` exits with a non-zero status when it reports a warning. Check the source with the project owner. Static checks can miss indirect commands. A clean report cannot establish that a project is safe.

On Git older than 2.54, Ariki writes classic hook files only in Git's default hooks directory and never overwrites an existing file or link. Linked directories trigger an earlier review warning. If the configured path points to another regular directory, `ariki init` stops with an error. This is not a review warning, so the project configuration files that `ariki init` writes first stay in place and no agent hooks are installed. Use Git 2.54 or newer to keep another manager and register hooks by name. An existing hook file stays unchanged and does not run Ariki's check for that event. To add it, call `ariki git <event> "$@"` from that file.

Ariki writes each hook's command before its event. If Git stops between the two, the registration is incomplete and the review reports it. Review it with the repository owner and restore the local configuration from a trusted backup before reinstalling.

## Reviewing a Git LFS warning

Only standard Git LFS filters (clean, smudge and filter-process, including skip mode), plain ssh for core.sshCommand and plain gpg for gpg.program or gpg.openpgp.program are eligible. Other values require review each time. Use a trusted PATH and check the programs separately. The shell guard denies direct approval requests when the client forwards them to Ariki. Keep the approval directory outside the agent’s writable sandbox. An interactive terminal alone cannot prove who is typing.

1. Run `ariki doctor --hooks` in isolation. If all detected commands are eligible and not yet approved, the report shows an ID. The ID identifies settings and cannot establish their safety.
2. Privately inspect local and worktree values and included files with a trusted editor. Check the programs and scripts they reference too. If unsure, stop and ask the maintainer. Keep sensitive values out of chat.
3. Replace ID in `ariki doctor --hooks --approve-commands ID` with the current ID. Type `approve` at the terminal. Run the diagnostic again and start a new session once all warnings are resolved.
4. Run `ariki doctor --hooks --forget-commands` to revoke approval.

Ariki stores a SHA-256 fingerprint in a private user directory outside the project. Changed command settings and other checkouts require separate approval. Each checkout keeps one approval, so approving new settings replaces the previous one. Restoring the exact settings you last approved matches again until revoked. The fingerprint cannot detect changes inside external programs. Warnings for hook downloads, altered registrations and symbolic links anywhere in the hook directory path remain active.

## The hooks do not run

If a hook seems silent, run `ariki doctor --hooks` in the affected checkout. For example, if Ariki reports `Command safety · pre-tool: registered · not observed`, review the definition in Codex with `/hooks`, ask Codex to run `git status` in a trusted checkout and check again.

Run `ariki doctor --hooks` to compare user and project hooks for Claude Code and Codex. Recent calls stay visible even when the project file is missing.

A match in both profiles indicates possible overlap. Client filters determine whether both run. Calls without a direct registration may come from a wrapper, a test or an earlier setup. History separates invalid inputs, policy blocks and failed edit checks. Ariki checks simple absolute executable paths, including commands with arguments, without running them. A process that crashes before reporting a call can leave no evidence.

- **Registered** means the event matches the installer. For `custom settings (review)`, check the event’s matcher and timeout. `ariki init` keeps those values and lists events with custom settings or duplicates for review. The simulated pre-tool test checks how each adapter handles a denied request in memory. It never runs the request.
- **Calls** count completed Ariki dispatches in this checkout over seven days. A denial is a valid response. Invalid inputs count malformed or non-object JSON. The report shows time since the last call and the longest duration. With telemetry off or unreadable, history is unavailable. A process that never started or timed out before recording can leave no trace. After two invalid inputs within an hour, the Ariki status line suggests `ariki doctor --hooks`.
- **External hooks** are never executed. Ariki checks simple absolute executable paths and certain quoted paths in enabled Claude plugins. For Claude or Codex user settings, repeat `--retired-hook /absolute/path` for each script your installer retired. Check the client logs for runtime failures.
- **Repair** with `ariki doctor --hooks --fix` only after reviewing the report. Answer `yes` to remove identical Ariki project groups. A sibling `.ariki.bak` preserves the original. Keep it private and out of Git. Restore by copying it over the edited file. An existing backup stops the repair. User settings stay unchanged.

Run `ariki doctor` to inspect wiring and `git hook list pre-commit` to see what Git will execute. Named hooks require Git 2.54+; on older Git versions Ariki writes classic hook files in Git's default hooks directory without overwriting existing ones.

## Compare a Codex inventory

If you have a current Codex `hooks/list` result, pipe **one object** from its `data` array to `ariki doctor --hooks --codex-inventory-stdin`. Select the entry for this checkout. Keep it private. Ariki reads the supplied snapshot without starting Codex, running hooks or granting trust. Run `ariki doctor --hooks` separately for local activity.

- Send a single JSON object up to 256 KiB through a pipe or redirection. The full response, an array and interactive input are rejected.
- `cwd` must exactly match the absolute checkout root. Include empty `errors` and `warnings` arrays and a `hooks` array. Each hook needs a boolean `enabled` and nonempty strings for `key`, `source`, `sourcePath`, `eventName`, `handlerType` and `trustStatus`.
- Use a fresh snapshot after any configuration change. Ariki compares direct Ariki commands in the project's `.codex/hooks.json` and `$HOME/.codex/hooks.json` by source, path, event and position. Wrappers and custom profile locations can fall outside this comparison.

For example, a synthetic inventory might produce this line.

```text
Configured timeout 10s · Command safety (project 0/1): listed, enabled, command unverified, slot trust: modified
```

The 10-second limit comes from the local handler definition. The report shows `unknown` if this value is missing or is not a positive integer. This setting cannot tell you how long a hook ran or whether it timed out.

`project 0/1` points to the second position in the first project group. Positions start at zero and can change on reload. This entry omits `command`, so `modified` describes only that position. Review the definition in Codex with `/hooks`.

If the inventory includes `command`, its text must match the local command exactly. A mismatch or an ambiguous match produces `discovery and trust unknown`. `not listed` means the snapshot has no entry for that source and event. Exit code 0 means the comparison finished, even if no direct commands were found. It cannot establish that a hook ran or enforced a rule.

This mode is incompatible with `--fix`, `--retired-hook`, `--approve-commands` and `--forget-commands`.

## Git warns that it cannot access a temporary directory

Run `git status --porcelain` in the same terminal or agent session. If Git succeeds and lists no paths, a warning alone should not block the check in Ariki 0.5.2 or later. Check `ariki --version`, then try `ariki guide` again.

If Git fails, check the error and the session’s access to the repository and temporary directory. Retry the Git command before running Ariki again.

## A check failed — what next?

Read the reported file name and rule, reproduce locally with `ariki check --stage`, fix the issue, stage the fix, and retry. If a tool is missing, check `ariki doctor` and `ariki setup`.

## Do the docs still match the code?

Kimün validates dead links and the agent context budget:

```bash
km docs refs --fail-on-dead
km docs context --max-tokens 12000
```

Enable `stale_docs = true` under `[gate]` to require doc updates alongside linked code changes, and use `km docs stale` to inspect older backlog.

## Only part of a file is staged

Code-health checks measure the exact staged content, whereas some linters inspect the working copy on disk (Ariki notes when this happens).

## Monorepos with many languages

Use `km impact --since-ref origin/main --affected` to list only the projects a diff reaches so you can filter test commands.

## My language is not scored by Kimün

Run `km loc` to see which languages Kimün reads. Unsupported files cannot fail health gates, while their linters, secret scans, and tests still run.

## My project already lints in pre-commit

Nothing to configure: at commit, Ariki inspects `.pre-commit-config.yaml`, lefthook, husky, lint-staged, and simple-git-hooks and skips duplicate tools automatically. Set `checks.skip_duplicates = false` if you want both to run.

## Diagnose hook failures

Run `ariki doctor --hooks` to find identical event, command and matcher registrations in Claude Code and Codex user and project profiles. The first pair shows zero-based group and handler positions. Review both registrations in the client. A match cannot prove duplicate execution. Ariki does not inspect what a custom script does.

If you already have Codex data, investigate a failure without replaying the action. Pipe one JSON object of up to 256 KiB to `ariki doctor --hooks --codex-events-stdin`. Set `inventory` to one current checkout entry from the `hooks/list` data array and `events` to 1–256 `hook/completed` notifications from the same configuration. Keep these data in local memory. Never paste real logs into issues.

Try this synthetic example at the repository root. The reported failure has exit code 5. An empty inventory leaves the candidate slot unknown.

```sh
python3 - <<'PYTHON' | ariki doctor --hooks --codex-events-stdin
import json
from pathlib import Path

inventory = dict(cwd=str(Path.cwd()), hooks=[], warnings=[], errors=[])
error = dict(kind="error", text="hook exited with code 5")
run = dict(eventName="preToolUse", source="user", displayOrder=2,
           status="failed", durationMs=4, entries=[error])
event = dict(method="hook/completed", params=dict(run=run))
print(json.dumps(dict(inventory=inventory, events=[event])))
PYTHON
```

The report separates status, duration and reported exit. Only a unique enabled, trusted or managed command in the inventory can yield a candidate slot. A block can be intentional. Review failed entries in `/hooks`. Exit zero means the report was produced. It cannot confirm enforcement.

The comparison covers common events. Equivalent commands written differently can be missed. In batch mode, missing `sourcePath`, `handlerType` or `displayOrder` in a notification leaves the candidate unknown.

## Observe synchronous Codex hooks

When building a Codex App Server client, opt in to `ariki doctor --hooks --codex-stream-stdin` for diagnostics during a session. Your client supplies the events. Ariki cannot attach to an existing terminal or recover earlier failures.

### Optional Node.js integration

Review and copy the three modules from [Ariki examples](https://github.com/ariki-tools/ariki/tree/v0.14.0/examples) into your client. The example looks for Git in `/usr/bin` and `/bin`. If Git is only installed elsewhere, adapt the fixed search path using a trusted system directory. Supply trusted absolute paths for the Ariki executable and local Git root. Never take the executable from repository settings. Pass the thread ID and a `request(method, params)` function that returns the RPC result on the same connection. Your client must emit each full notification as `notification` and disconnection as `close` on a Node.js EventEmitter.

Start observation before the turn. Your client retains control of approvals and supplies the turn and display functions below.

```js
import {observeHooks} from "./codex-observer.mjs";

const observer = await observeHooks({binary, cwd, threadId, request, events})
  .catch(() => null);
try {
  await runTurn();
} finally {
  const result = await observer?.close();
  if (result?.complete) showLocalReport(result.report);
  else showUnavailable();
}
```

The report arrives on close. If starting the observer throws an exception, the example hides the executable path and reports that diagnostics are unavailable. Treat disconnection, missing pairs or reader failure as unavailable diagnostics. A complete capture does not prove enforcement. Restart after any configuration change. Inventory and shutdown each have a five-second timeout.

### Manual integration

Use a dedicated local pipe. Send the checkout entry from `hooks/list` first, then synchronous `hook/started` and `hook/completed` notifications for one thread, one JSON object per line. Use the [example filter](https://github.com/ariki-tools/ariki/blob/v0.14.0/examples/codex-hook-feed.mjs) in your client. Pass the diagnostic process’s stdin, inventory entry and thread ID to `hookFeed`. Subscribe `observe` before the turn, unsubscribe and call `close()` at the end. Restart capture after configuration changes. Keep the feed in memory. Never pipe the full conversation or the entire Codex output.

Streaming requires `sourcePath`, `handlerType` and `displayOrder` on both notifications to compare their positions. Missing fields end the stream with an error. Use batch mode for incomplete positions. Check `active()` after setup and writes. The example stops on a pipe error, an oversized line or more than 1 MiB queued. Monitor the diagnostic process exit status to detect rejected input.

Each line is limited to 256 KiB including the newline. Capture at most 256 runs. Each matching pair is reported immediately. Incomplete input, overlapping starts for the same ID and thread changes return an error. Earlier lines describe only their individual pairs. Use candidate positions as hints for review in `/hooks`.

Synthetic check from the Ariki source checkout

```sh
cargo build
node tests/codex-hook-feed.mjs | target/debug/ariki doctor --hooks --codex-stream-stdin
```
