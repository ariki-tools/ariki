# 0014 Which checks stop a change?

- Status: proposed
- Related to [issue 81](https://github.com/ariki-tools/ariki/issues/81) and [reusable policies](0002-reusable-policies.md).

## Motivation

When a team sees that 20 commits stopped this week, it needs to know whether
people found problems in the code or could not start a required tool.
The [Git command](../../src/commands/git_cmd.rs) already measures elapsed
milliseconds. A failure message might include a file name, a secret or a
line of source. A fixed category is sufficient to count causes.

## Design

Keep the existing local telemetry switch, retention, event name, rule and
one event per invocation. Disabling telemetry prevents the new data from
being written. Keep causes local even when the user enables OpenTelemetry. Exclude them from every exporter. Do not replay commands or rewrite
old rows. Keep gate decisions independent of the recorder.

Collect a typed check ID and outcome where the check produces a blocking
finding. Carry that pair through aggregation. Never extract it from prose,
a command, a path, tool output or an arbitrary configuration key. Use a
closed Rust enum with stable wire names. Start with `complexity`,
`duplication`, `score`, `lint`, `secrets`, `docs`, `test`, `review`, `branch`,
`commit_message`, `infra`, `git_command_approval` and `unknown`. Use
`git_command_approval` only for an explicit gate refusal of an unapproved
Git command. Adding any ID or outcome requires review and a new schema
version. Readers encountering a newer schema count the run as unrecorded. A legacy producer
without a classification contributes `unknown`. Every blocking finding must
have a corresponding pair. Warnings and optional missing tools never count
as causes of a block.

Use typed process evidence. A confirmed spawn error, timeout or terminating
signal means unavailable. A documented tool-specific diagnostic exit means
finding. A nonzero shell exit alone, including 126 or 127, can be an explicit
exit chosen by a script. Record unknown unless the runner independently
confirms a startup problem or a documented diagnostic.

For failed pre-commit, commit-msg, pre-push and agent Stop gates only, use
the existing local detail field for a bounded, versioned set of pairs.

```json
{"schema":1,"causes":[["docs","finding"],["test","unavailable"]]}
```

Use `finding` for a completed check reporting a problem, `unavailable` for
a required check that could not complete, and `unknown` for ambiguous
evidence. Count each distinct pair once per invocation. Sort by wire name.
With 13 IDs and three outcomes, at most 39 pairs can appear. Reject input
larger than 1,900 bytes, duplicate keys, extra fields, unknown versions, invalid
types or unrecognized pairs. Treat an empty cause set on a failed row as
unrecorded. Do not copy old detail values into output or errors.

Show the number of blocked invocations per check and per distinct (check, outcome) pair in
`ariki stats` and its JSON output. A single run can have several causes.
Count each check once per run even when it has two outcomes. Never sum
the cause counts to compute total runs. Report the number of blocked runs
without usable evidence separately. A valid `unknown` pair is evidence
that classification was attempted. An older row without pairs is not.
Apply existing time and scope filters before counting. Preserve all existing
JSON keys and their meanings. Add `gate_causes` with `by_check` (ID to run
count), `by_pair` (ID to outcome to run count) and `unrecorded` (run count).
Do not expose stored detail strings.

## Alternatives

Storing error messages exposes private data. One event per finding changes
the meaning of existing reports. An external analytics service adds a
network dependency. Counting only the first failure hides concurrent causes.

## How we will measure it

Use a disposable local database and synthetic cases for each boundary.
Exercise a real block at each of the four boundaries and inspect stored
pairs. Combine docs/finding twice, test/finding and docs/unavailable in
one run. Expect one blocked run, one count each for docs and test, and
one count each for the three distinct pairs. Check that passing runs,
warnings, optional missing tools and a Stop released by its retry budget
record no causes. Mix old and malformed rows into the same period. Verify that the
totals remain correct and both human and JSON output mark the gaps.

Place distinct markers in paths, tool text, source, settings, prompts and
legacy detail. Inspect new detail bytes and both reports for leakage.
Enable OpenTelemetry with a local test collector and assert no causes or markers reach it.
Verify that telemetry off creates no new rows, unavailable storage has no
effect on the gate, and a sub-millisecond measurement is never rounded up
to fabricate a duration. Benchmark recording cost and report time against
the same base. Require English and Spanish documentation before release.
