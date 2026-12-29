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
