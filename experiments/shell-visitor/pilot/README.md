# Temporary shell observation pilot

This experiment answers one question. Given the same shell command and
Ariki's built-in defaults, would checking additional literal commands
change the guard decision? It cannot evaluate custom project rules or
tell whether an agent honored a decision. A difference needs review.
No client settings are changed by the build, the tests or the collector.

## Start with disposable inputs

Use a reviewed checkout on macOS or Linux, Rust 1.91 or later and Python
3.10 or later. From `experiments/shell-visitor`, build in a new private
directory outside all repositories. Keep the directory private and use
a trusted parent with no shared write access.

```sh
kit=$(mktemp -d "$HOME/ariki-pilot.XXXXXXXX")
export CARGO_TARGET_DIR="$kit/build"
cargo test --release --locked
cargo build --release --locked --example pilot_worker
python3 -IBS pilot/test_pilot.py "$kit/build/release/examples/pilot_worker"
install -m 700 "$kit/build/release/examples/pilot_worker" "$kit/pilot_worker"
install -m 600 pilot/pilot.py pilot/collector.py pilot/sample.sh "$kit/"
python3 -IBS "$kit/pilot.py" start codex
```

The controller checks ownership and permissions and tries a synthetic
command before opening the socket. On success it prints a temporary socket
path on stderr. In a second terminal set `kit` to the same absolute
directory and replace the endpoint below with that exact path.

```sh
printf '%s' '{"tool_name":"exec_command","tool_input":{"cmd":"scan"}}' |
  ARIKI_PILOT=/tmp/ariki-pilot-EXAMPLE/codex /bin/sh "$kit/sample.sh"
```

Expect silence in the second terminal. Press Ctrl+C in the first.
Expect one JSON report with `compared` and `unchanged` equal to 1.
The endpoint is now stale. Starting again creates a new path.
A collector exit of 2 means startup failed. Check the private copy,
its modes, Python flags, platform and the worker build.

## Before connecting a client

Only the session owner should opt in. Use a disposable profile and a
synthetic repository first. Keep the normal guard installed and verify
that it still blocks a known test rule. Never substitute this observer
for a required hook. Do not register it globally or commit it to a project.
The caller must support a second independent hook with empty output.
Confirm that an early close of stdin is tolerated, including disabled
and busy cases and events over 64 KiB. Stop if the client reports a hook
failure. Client-level behavior remains unverified.

The collector accepts `claude`, `codex`, `agy` or `cursor`. Select the
matching shell event only. For a reviewed supplementary hook, use a
fixed absolute path to the private copy in a POSIX shell command.

```sh
if [ -f "/absolute/private/kit/sample.sh" ]; then
  /bin/sh "/absolute/private/kit/sample.sh"
fi
exit 0
```

This success exit applies solely to the optional measurement. Keep the
security hook in its own entry with its original exit behavior. Use a
one-second client timeout where supported. Set `ARIKI_PILOT` to the
fresh endpoint only for the process you intentionally launch. Never
export it in a startup file. Descendants may inherit that variable.
A client which filters the variable will produce no observations.

Stop with Ctrl+C. The collector also ends after 600 seconds or 100
successful grants. A failed grant does not consume a slot. Stopping
closes the listener and gives a granted sample up to 400 ms to reply
before printing the report. Remove the
supplementary entry and close the disposable profile before removing
the kit. An installed entry still costs a shell launch when inactive.

## Reading the report

Only counters and fixed labels appear in the final JSON. `unchanged`,
`allow_to_ask`, `allow_to_deny`, `ask_to_deny` and `weaker` sum to
`compared`. The candidate keeps the strongest decision, so `weaker` is
an invariant check. `unresolved` and `shadow_over_20ms` can overlap other
counts. The timing covers only the in-process comparison.
`unmeasured` covers invalid or unsupported inputs. `timeout` and `failed`
are operational outcomes. Busy or disconnected senders can drop samples
before admission. Counts cannot establish coverage or a false-positive
rate. No review labels are inferred from session data.

## Isolation and remaining risks

- The sampler checks a private socket and tries an exclusive lock on its
  executable. Busy samplers exit without reading stdin. A connection and
  a grant each have a 25 ms budget. The collector waits up to 400 ms for
  one result byte. It has no access to the hook input through that socket.
- The worker receives stdin directly, an empty environment and a fixed
  agent name. It accepts up to 16 KiB of JSON and commands up to 4,096
  bytes. It can discard up to 1 MiB more to let the writer finish.
  The sender allows 150 ms for the worker and reaps it on timeout.
  These budgets exclude some OS startup and scheduling delays.
- The launcher disables core files. Linux additionally limits virtual
  address space to 64 MiB and requires the worker to disable dumpability
  before reading input. macOS has no equivalent hard memory bound here.
  Platform crash reporting and client logs are outside this experiment.
- The pilot does not persist commands, paths, rules, per-event results
  or session IDs. Input exists in worker memory. Processes under the same
  user account are trusted. The socket is temporary and the report goes
  to stdout. Most abrupt exits lose the report and can leave a stale socket.
  Never use this for restricted sessions or where local processing of
  command text is prohibited.
