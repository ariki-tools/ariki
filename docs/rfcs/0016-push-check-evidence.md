# 0016: Count completed standalone push checks

- Status: proposed
- Scope: opt-in local observation. This proposal does not change current behavior.

## Motivation

A pre-push script can run `ariki push-check --base REV` and then run a
second tool. Today the first command can succeed and the second can reject
the push. Neither outcome produces a native Ariki Git pre-push event.
Switching to `ariki git pre-push` just to count checks would change how
the base is chosen and when review runs.

## Design

Only `push-check --record-local` requests observation, once for that
invocation. There is no environment switch or inherited opt-in. Without
the flag, or with telemetry disabled, the observer performs no file I/O.
The observer never edits a checkout, index, refs, configuration or gate.

One completed gate may append one local row. Two successful writes count twice.
Record a timestamp, the existing checkout key, elapsed milliseconds, a
fixed standalone source and phase, and one result. Use `ok`, `fail-policy`,
`fail-technical`, `fail-mixed` or `fail-unclassified`. Require typed evidence
for any classification. A failure without it stays unclassified. Do not
record invocation errors, missing bases, interruption before completion
or internal errors that prevent a gate from returning a result. No revision,
ref, remote, arguments, session, output, findings or new identifiers.

Use a separate, owner-only SQLite file outside Git under the private Ariki
data directory. Never add rows to the events database, invoke exporters
or read the file in existing reports. Only explicit local observation may
create this file in an existing verified directory. Reject links and unsafe
companions. Do not initialize the directory from this command. Use zero
lock wait and no retries. File I/O may still stall on unhealthy storage.
A storage error must leave output, exit code and the original gate untouched.
Missing records mean unknown coverage.

Before rollout, document the flag, fields and limitations in help and both
guides. Keep data until the owner deletes the separate file with all clients
stopped. Explain deletion, including SQLite companions, and that a passed
check cannot confirm a push. A future reader must label standalone results
separately from native hooks.

### Compatibility and consent

Shared scripts must check local user consent and binary support before
adding the flag. Keep the original invocation otherwise. Never retry a
failed gate to discover support. Disabled telemetry always wins. The
checkout key is the absolute Git worktree path and can link rows to
existing local history. Explain this before opt-in. Document how to
prepare a private data directory and verify a recorded row separately.
Help must disclose the write outside the repository.

Capture elapsed time and flush normal output before recording. Preserve
normal signal handling during the write. Test interruption for the same
signal exit as an interrupted foreground process, with either one complete
row or none. Test that neither the file nor its companions are opened or
created without the flag or when telemetry is disabled.

## Alternatives

A wrapper can record its own outcomes locally. This remains useful for the
whole chain but cannot establish which inner gate completed. Estimating
pushes from commits loses retries and pushes of existing commits.

## How we will measure it

Use disposable repositories and a local bare remote. Exercise a divergent
target, a stacked branch, a failing downstream hook and repeated invocations.
Compare enabled and disabled commands for identical gate results, base,
output and exit codes. Assert distinct counts for native and standalone
checks and zero new rows on opt-out. Verify no export and no sensitive
fields. Test invalid arguments, missing bases, interruptions and unclassified
failures. Compare old and new readers and exporters against coexisting
databases. Inject storage faults and verify zero extra gate calls and
identical exits and output. Across 100 paired runs for writable, locked
and absent storage report median and p95 overhead. Require p95 below
20 ms for each case before rollout. Acceptance requires maintainer review.
