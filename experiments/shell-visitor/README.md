# Offline shell visitor experiment

This offline crate compares Brush 0.5.0 with the [RFC 0011 oracle](../../docs/rfcs/0011-shell-cases.json).
It has its own workspace and lockfile. The Ariki binary does not depend on it.
From this directory run `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings`.
Use a separate target directory to avoid leaving build artifacts in the checkout.

The visitor reads synthetic inputs compiled into the tests. It never calls a shell.
The comparison checks 22 ordered IDs, syntax errors, exact program byte ranges,
roles, scope labels and an artificial decision. Other tests cover text that looks
executable, unresolved context, partial traversal and the 4096-byte boundary.
A traversal stop preserves previously observed denials and prompts.

## Limits

An allow result means only that the fixture policy found no reason to object.
The oracle uses depth labels, not unique scope identities. This prototype
recognizes a narrow subset of redirects, assignments and literal wrappers.
Simple commands retain their program and later siblings when an argument
or redirection is unresolved. Only an explicit `ariki run` can contribute
a queue child. Literal paths and numeric descriptor copies such as `2>&1`
are recognized. Path-qualified programs retain their spelling but remain unresolved. The visitor flags a finite list of indirect launchers including `eval` and
`xargs`. It flags every `find` invocation without interpreting its options.
Unrecognized launchers may still look direct. Assignment arguments are
checked for substitutions. Prefix assignments and redirection targets
with expansions can remain unresolved without visiting their contents. Compound commands and substitutions
share an eight-level traversal budget. Only subshells and substitutions
advance the scope label.

The visitor cannot resolve function calls, evaluate variables, model a working directory,
or guarantee that it has found every nested action. Its limits do not bound
parser memory or execution time. Never use this experiment to approve commands.

Before considering integration, repeat the comparison with another parser
on both target platforms. Measure cold latency and memory, exercise
cancellation and check adapter behavior as described in [RFC 0011](../../docs/rfcs/0011-shell-analysis.md).

## Interpretation

For a two-part chain starting with a directory change, the semantic labels
`change-dir` and `command` take precedence over `left` and `right` (case 19).
The experiment tracks incomplete evidence separately from the toy decision.
An unresolved sibling cannot erase a known prompt or denial. Command
substitutions inside double quotes and expanding here-documents are parsed
recursively. A quoted delimiter keeps the body literal. Tab stripping can
break source coordinates, so expanded tab-stripped bodies remain unresolved.
The test runner installs no tracing subscriber. Keep parser tracing off,
since the dependency can include source text in diagnostics.

## Replay and measurement

The experiment imports the local Ariki library and replays its existing
guard tests. The replay checks that each decision stays identical. A
separate set of fixtures checks new detections and incomplete traversals.

Build with `cargo build --release --locked --examples`. Run the executables
`current` and `shadow` in the target directory under `release/examples`.
Each takes one numeric fixture ID from 1 through 22. Both read the same
embedded corpus and use the same anchored extra denial for `^inspect$`.
The current variant evaluates the full input. The shadow variant also
rechecks literal commands with no arguments, assignments or redirects
outside deferred definitions. Both use the real guard for every decision.
The separate toy prompt for `build` is absent from both measurements.

Expect denials on rows 9, 11, 18 and 21. Score the 15 other resolved
rows as negative controls. Report rows 14–16 separately. Their unchanged
baseline decisions do not establish safety. The current guard does not
report traversal status. A visited row means only that the experiment
did not flag an unresolved construct.

For a local latency sample, start a fresh process for each ID and variant.
Alternate the order within each pair, reversing it on successive rounds.
Discard one warm-up round, then record ten rounds. Time process creation
through exit, including fixture decoding and output capture. Report the
median and nearest-rank p95. Measure peak resident memory in a separate
pass, one process per ID. Compare the sizes of these two example binaries,
not the installed CLI. Keep only IDs, decisions, coverage and measurements.

### Local observation on macOS arm64

At experiment commit `81dd5c1` against the 0.15.0 guard, the current example denied
row 18. The shadow example also denied 9, 11 and 21. Neither blocked
any of the 15 negative controls. The shadow visitor flagged 14–16 as
unresolved. Both returned the original decision on these rows. This
compares a proposed command-level interpretation of one anchored rule
with its existing behavior. It does not establish that every project
wants whole-input rules applied to individual commands.

| Example | Fresh processes | Median | p95 | Peak RSS (bytes) | File (bytes) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Current | 220 | 6.719 ms | 7.634 ms | 5,734,400 | 2,814,704 |
| Shadow | 220 | 6.812 ms | 7.819 ms | 5,963,776 | 3,402,000 |

These measurements include startup on a warm filesystem. A single local
series cannot isolate the parser cost from scheduling noise. Neither
example includes a real client, hook dispatch or production configuration.

### Replaying the expanded corpus

First run `cargo test --release --locked` for the full RFC oracle. Its
fixture test compares names, byte spans, roles, scopes and the toy verdict
including prompts for `build` on rows 3, 4, 17 and 22.

Build the three release examples together in a trusted checkout with
`cargo build --release --locked --examples`. Run
`cargo run --release --locked --example replay` after that build.
The replay launches the sibling `current` and `shadow` binaries with an
empty environment and a numeric fixture ID. It checks the expected reply
of each process for the separate denial-only policy. The four prompt
rows are negative controls here. Rows 14–16 retain the baseline allow
decision with an unresolved flag. Timing checks alone cannot verify
traversal or prompt preservation. Use a fresh build
directory to avoid mixing revisions. Timing starts just before launch and
ends after output capture. The harness assumes the fixtures terminate.

For an independent syntax comparison, run `python3 -IB compare_tree.py`
in an isolated Python environment with tree-sitter 0.27.0 and
tree-sitter-bash 0.25.1. These optional research packages are separate
from Ariki installation. The script checks literal command names and
UTF-8 byte ranges. It keeps the dynamic name on row 14 as `?`. A queue
child is an argument to the shell, so only the Ariki visitor checks that
child and its role. Recovered trees with errors count as rejected.

On macOS ARM64, Tree-sitter matched all shell spans on 18 rows and
rejected both malformed rows. A successful script exit means the recorded results are unchanged. It also rejected valid rows 4 and 5.
The separate Brush fixture test matched the RFC facts, including roles and scopes,
and expected syntax results on all 22 rows in both environments below.
Keep Brush as the candidate for further offline testing. Tree-sitter
would need a way to retain evidence when those valid inputs are rejected.

### ARM64 replay of the visitor at 36f6173

| Environment | Example | Median | p95 | File (bytes) |
| --- | --- | ---: | ---: | ---: |
| macOS, Rust 1.101.0 | Current | 4.864 ms | 6.268 ms | 2,814,704 |
| macOS, Rust 1.101.0 | Shadow | 5.023 ms | 6.575 ms | 3,402,256 |
| Linux container, Rust 1.91.1 | Current | 2.650 ms | 3.938 ms | 3,467,968 |
| Linux container, Rust 1.91.1 | Shadow | 2.740 ms | 4.149 ms | 4,090,512 |

Each row covers 220 fresh processes after warm-up. The Linux container
had two CPUs and no network. Compare variants within each environment.
Both runs reproduced the four expected shadow denials, the single baseline
denial and zero false positives on the 15 negative controls. Rows 14–16
remained unresolved in shadow mode. This small corpus cannot estimate a
production false-positive rate. Peak memory, cancellation, resource bounds
and end-to-end adapter behavior remain open before enforcement.

### Traversal limits and cancellation

The visitor stops before processing item 257. Each command, suffix item
and parsed word piece costs one unit. Nested substitutions share the
counter. The 256-unit ceiling is an experimental choice. It bounds those
visits only. Brush can allocate and parse the full input first. Prefixes,
case patterns and argument collection also have work outside that count.
The existing byte and nesting budgets still apply. The tests cover the
last accepted unit, the next unit, a malformed 4096-byte UTF-8 input,
and retention of earlier denials and prompts after exhaustion.

After building the release examples, run the trusted `isolation` example
without arguments. It starts only copies of itself with fixed synthetic
cases and an empty environment. A worker checks that an earlier denial
survives the visit limit and that malformed input remains unresolved.
The parent waits up to five seconds for confirmation. It checks a normal
exit, cancels a repeated workload 500 ms after readiness, waits for the
worker to exit and checks another normal run. Unix cancellation requires
a kill request and a reaped SIGKILL status. A missing confirmation fails
the probe. The 500 ms interval exercises cleanup, not hook latency.

The 27 release tests and the isolation probe passed on macOS and Linux
ARM64. On Linux the probe ran under `prlimit --as=67108864 --core=0`
with a 64 MiB virtual address limit per process. On macOS a single
`/usr/bin/time -l` sample of `isolation once` peaked at 6,356,992 bytes
of resident memory. These measure different things. Neither establishes
a portable memory ceiling or a safe response to allocation failure.

The repeated workload can be stopped between parser calls. This test
does not prove that Brush supports interruption within a call. The
supervisor exists only in this example. Production hooks remain unchanged.

### Comparing pre-tool replies offline

Run `cargo test --release --locked --test adapters`. The matrix feeds 28
synthetic commands through each of the four input adapters. For each one
it checks the decoded command, the current pre-tool dispatcher response,
the shadow decision, traversal status and the full candidate JSON reply.
An equal-severity finding keeps the original rule and explanation. A
stronger finding supplies its own reason. No reply goes to a client.

| Ariki adapter | Allow | Ask | Deny |
| --- | --- | --- | --- |
| Claude Code | No output | `permissionDecision: ask` | `permissionDecision: deny` |
| Codex | No output | `permissionDecision: deny` with instructions for the user | `permissionDecision: deny` |
| Cursor | No output | `permission: ask` | `permission: deny` |
| Antigravity | `decision: allow` | `decision: ask` | `decision: deny` |

The table describes the JSON Ariki produces. A missing reply leaves the
client's permission flow in control. The Codex adapter can emit the same
decision string for a prompt and a denial. Check the underlying policy
decision and the reason separately when comparing results.

The 22 RFC rows use the replay policy above. Six additional inputs cover
a built-in prompt, a prompt followed by a stronger denial, an unsupported
pipeline and three quoted data controls. Per adapter, rows 9, 11 and 21
change from allow to deny. One additional case changes from ask to deny.
The remaining 24 decisions stay the same. None decrease in severity.

Unresolved traversal remains a separate signal. For instance, rows 14–16
retain the baseline decision even though traversal is incomplete. The
Antigravity adapter would encode that baseline as an explicit allow.
Do not interpret that response as proof of complete analysis. These
tests establish neither client dispatch nor enforcement. Keep the
candidate offline until unresolved behavior has a reviewed policy.

### Observe decisions without changing replies

From this directory, run the opt-in experiment and its tests.

```sh
cargo run --quiet --release --locked --example observe
cargo test --release --locked --all-targets
```

The example replays the 28 synthetic inputs above through each adapter.
It returns the current dispatcher's outcome to the harness, including its
original rule, reason and JSON. The candidate can only update counters.
The harness discards the replies and writes one JSON summary to stdout.
No hook is installed. It ignores stdin and does not read agent profiles
or save observations to Ariki's event database.

The report has `schema: 1`, `source: synthetic` and four fixed agent keys
under `agents`. Each value contains counts only. The same 28 inputs run
four times, so 112 comparisons represent 28 distinct scenarios.

| Counts per agent | How to read them |
| --- | --- |
| `compared`, `unmeasured` | Empty commands, commands over 4,096 bytes and unknown baseline decisions are excluded from comparisons. |
| `unchanged`, `allow_to_ask`, `allow_to_deny`, `ask_to_deny`, `weaker` | These add up to `compared`. Any weaker decision requires investigation. Compare policy decisions before client encoding. |
| `unresolved` | Overlaps the decision counts. A command may have a known finding and incomplete traversal. |
| `controls`, `restricted_controls`, `unresolved_controls` | 15 RFC negative controls and three quoted inputs should remain allowed. Count restrictions and incomplete analyses independently. |
| `shadow_over_20ms` | Counts comparisons taking more than 20 ms inside the process, including the candidate's baseline recheck. It excludes startup, input decoding and the original dispatcher. |

Control labels come from the independent RFC verdicts. Both `allow` and
the toy `ask` for `build` are negative controls for the denial-only replay.
Rows 14–16 have an `unknown` label and remain outside that denominator.
The three quoted examples are negative by construction. The candidate
starts from the raw guard and takes the stronger verdict. Thus `weaker`
checks an invariant against the dispatcher. It cannot detect a missed
action by itself. Tests check that both baseline paths agree on each input.

Each adapter should report 24 unchanged decisions, three
allow-to-deny changes, one ask-to-deny change and six incomplete analyses.
None of the 18 negative controls should be restricted or unresolved.
A change in severity alone does not establish a false positive.

The probe runs synchronously in its own example process. It has no
production timeout or crash containment. Keep it out of client hook
configuration. Live traffic needs a separate review of process isolation,
resource limits and consent before any collection.

### Optional local pilot

The [private pilot guide](pilot/README.md) describes a separate, temporary
observer with a foreground collector. Start with the synthetic smoke test.
The pilot is outside the Ariki binary, installer and normal hooks. Review
the code and the client's behavior before connecting a personal session.
