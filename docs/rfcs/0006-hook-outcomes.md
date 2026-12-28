# 0006: Distinguish a hook failure from a policy block
- Status: proposed

## Motivation

A developer sees a branch protection message and “hook exited with code 1”
in the same turn. Which check failed? A guard can return a valid denial
and exit successfully. A second handler might fail independently. Timing
alone cannot connect the two.

[Ariki 0.8.0](https://github.com/ariki-tools/ariki/blob/3f1ea5e/src/telemetry/activity.rs)
counts completed Ariki dispatches per checkout. It cannot observe a sibling
process that the client runs separately, or its own failure to start.
[The live hook experiment](https://github.com/ariki-tools/ariki/pull/46)
tests enforcement. This proposal addresses attribution when something goes
wrong. It changes no installed hooks, product defaults or stored data.

## Design

A developer should be able to see separate rows like these. The numbers
are illustrative.

| Client event | Source and position | Outcome | Time | Reported exit |
| --- | --- | --- | --- | --- |
| PreToolUse | user 2 | blocked | 7 ms | unknown |
| PostToolUse | plugin 4 | failed | 32 ms | 1 |

Keep the client outcome, process exit and Ariki decision separate. A
completed process does not prove enforcement. Never turn a missing event
into a pass or assign a nearby error to a known guard.

### What can be observed

* **Ariki dispatch.** Use existing check and policy categories. Show a
  diagnostic category such as invalid input only when the adapter knows it.
* **Client notification.** Prefer the client's structured status, elapsed
  time and origin. Display position is a hint within one configuration.
  It can change and is never a stable hook ID. Show a human-readable name
  only when a trusted registration maps uniquely to the run. Otherwise
  direct the user to the client's hook list.
* **Process boundary.** A future opt-in integration could report a numeric
  exit, signal, timeout or launch failure for a handler it owns. Preserve
  the original streams, decision, exit and timeout. Do not wrap arbitrary
  commands discovered in a repository. Do not silently change a trusted
  command, retry it or approve a new definition.

Keep diagnostics local and transient by default. Do not collect raw
arguments, payloads, output, paths, free-form labels or session identifiers.
Never send a diagnostic to an agent or analytics automatically. Any later
persistence needs explicit scope, retention and deletion controls.

### Offline experiment

The developer probe reads one JSON notification per line from stdin.
It does not connect to a running CLI, replay hooks or read session logs.
Use synthetic data. Never save a real client stream to make a fixture.

```sh
python3 -B tests/test_hook_outcomes.py
python3 -B tests/hook_outcomes.py <<'EOF'
{"method":"hook/completed","params":{"run":{"eventName":"postToolUse","source":"user","displayOrder":2,"durationMs":7,"status":"failed","entries":[{"kind":"error","text":"hook exited with code 5"}]}}}
EOF
```

This reduced example contains only the fields under test. Inspect the
installed Codex schema with `codex app-server generate-json-schema --experimental --out <temporary-directory>`.
In Codex CLI 0.179.0, `ServerNotification.json` includes `hook/completed`.
The run in `v2/HookCompletedNotification.json` has no dedicated exit code
or script name. For failed runs only, the probe recognizes one exact
English error entry with a nonzero code through 255. Treat that number as
a reported hint. The UI may produce a message absent from the notification.
A localized message, extra text or conflicting errors leave the code null.
Unknown categories stay unknown. A malformed or oversized line stops the
probe without echoing the input. Unrelated notifications are ignored.

### Locate a candidate in a single inventory snapshot

Run `python3 -B tests/codex_hook_inventory.py` on macOS or Linux with Codex
on PATH. It starts a disposable app server and lists two untrusted user
handlers. It never starts a turn, approves a handler or runs its commands.
With Codex CLI 0.179.0 the two handlers occupied separate positions in the
same group. Neither was eligible for attribution in a synthetic failure.
The inventory is real. The completion events in this test are simulated.

For a controlled replay, pass `--inventory` to `tests/hook_outcomes.py`.
Prepend one JSON line containing the single checkout entry from the
`hooks/list` result's `data` array, including empty `errors` and `warnings`.
Keep the stream in memory and use only events from that same configuration.
Discard the snapshot on reload. Never infer historical identity from a
fresh inventory.

For a unique enabled, trusted or managed command with matching event,
origin, source path and display order, the reader recognizes Codex's
observed JSON key shape. It emits only zero-based group and handler
indices. For example, a PostToolUse candidate with group 2 and handler 0
points to `hooks.PostToolUse[2].hooks[0]` within that source. Ambiguity,
unknown key formats and untrusted entries yield a null candidate.
The key format is version-specific. The notification lacks a registration
hash, so reordered or replaced hooks can make an old snapshot misleading.
Never use this hint for policy decisions.

### Live result for two SessionStart handlers

On macOS with Codex CLI 0.179.0, a reviewed user profile produced two
starts and two matching completions during one successful local turn.
Both handlers took 4 ms. Timing would not have distinguished them.

| Group | Handler | Controlled command | Client status | Reported exit |
| --- | --- | --- | --- | --- |
| 0 | 0 | `exit 0` | completed | unknown |
| 0 | 1 | `exit 5` | failed | 5 |

The control command was known in advance. Its completion had no numeric
code, so the reader left that field null. The failure matched the second
handler and the expected code. This verifies attribution for this fixture
only. It cannot identify a past failure in another session.

To reproduce with a local app-server client:

1. Isolate HOME, CODEX_HOME and the working directory. Point a temporary
   model provider at an HTTP stub bound only to loopback. Return a fixed
   Responses event stream with a text reply and a completed response.
   Use no credentials. Keep the stream in memory.
2. In the temporary user `hooks.json`, put the two commands above, in
   order, in one synchronous `SessionStart` group matching `startup`.
   Use a five-second timeout per command. Start a fresh app server and
   initialize with experimental notifications enabled. Read `hooks/list`
   for the temporary checkout and verify both entries are untrusted.
3. Start an ephemeral read-only thread with `sessionStartSource` set
   to `startup`. Send `turn/start` with one fixed text input. Wait for
   `turn/completed` and confirm the stub received the request. Expect
   zero hook runs before trust. Opening a thread alone produced no events
   even after review. Codex runs pending hooks on the
   [first turn](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/core/src/session/turn.rs#L402).
4. Have the operator inspect both exact commands in `/hooks` in the same
   disposable profile. If approved, close the UI and repeat with a fresh
   app server and inventory. Check both definitions are unchanged and
   trusted. Never grant trust in the test code.
5. Pair `hook/started` and `hook/completed` by run ID within the thread
   in memory. Require two distinct pairs with matching coordinates and
   the outcomes above. Reject missing or duplicate events. Discard the
   profile and raw notifications when done.

The offline reader consumes completions. The live test driver handled
pairing separately. The synthetic regression replays completions in reverse
order to check that their arrival order does not determine attribution.

### First product trial

Use a disposable profile with reviewed handlers. Have one return a valid
denial and another fail on a separate harmless action. Compare the host's
actual notifications with independent process observations. Repeat with
two handlers on the same event, a missing executable, a timeout and an
interrupted client. Keep the runtime observer opt-in until the source and
identity mapping are demonstrated for each client. Without an event feed,
report external execution as unknown. Do not infer support in other CLIs
or IDEs from the Codex schema.

## Alternatives

The existing doctor is sufficient for aggregate Ariki activity. Replaying
unknown handlers could repeat side effects. Capturing full stderr would
expose arbitrary content. A native event feed can avoid both problems
when the host makes one available.

## How we will measure it

Record correct, incorrect and missing attribution separately. Require zero
false assignments and zero leaked fixture secrets. Compare decisions,
exit codes and marker files with diagnostics on and off. Reject any change
in enforcement or duplicate dispatch. Measure added latency before enabling
any integration on a critical path. Publish the unsupported cases alongside
the verified combinations.

### Three-handler capture with Ariki 0.13.0

A disposable Codex 0.179.0 client on macOS completed a loopback turn with
three untrusted handlers. There were no runs and the reader reported an
incomplete capture. After manual review, a fresh inventory and a new local
turn produced three synchronous SessionStart pairs. All took 5 ms. The
successful handler had no reported exit. The other two reported 5 and 255
at positions 0/1 and 0/2 respectively. The fixture used the stream reader
and filter, before the reusable Node observer existed. It establishes
neither enforcement nor the cause of failures in other sessions.
