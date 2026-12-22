# 0004: Verify hooks across real clients
- Status: proposed

## Motivation

A contributor sees a green adapter test, yet a command runs that they
expected the client to block. Where did the decision go? A file on disk,
a hook listed by the client, a callback received by Ariki and a decision
honored by the client are four different observations.

## Design

Start with a developer experiment. Keep the default gates, doctor output,
hook protocol and stored data unchanged while we collect evidence.

### Reproduce the Codex inventory check

From the repository root on macOS or Linux, run
`python3 tests/codex_probe.py` with Python 3.9+, Git, Ariki and Codex on
PATH. This tests the installed binaries. Record their printed versions.
The script creates a temporary home and Git repository, copies only the
checked-in PreToolUse group and asks the Codex app server for its inventory
using experimental `hooks/list`. It never grants trust or requests a model
turn. It invokes the Ariki adapter directly with two synthetic Bash inputs.

| Observation on macOS | Codex CLI 0.179.0 and Ariki 0.8.0 |
| --- | --- |
| Project manifest alone, fresh profile | Absent from inventory |
| Same manifest at both levels | User listed as untrusted, project absent |
| Direct adapter, ordinary command | No objection |
| Direct adapter, command matching the temporary rule | Explicit denial naming the rule |
| Real tool dispatch and enforcement | Unverified |

The first run rules out duplication between scopes as a necessary condition
for this result. The experiment leaves project trust untouched. It cannot
distinguish trust filtering from other project discovery behavior or prove
what an interactive session loads. A zero exit means the inventory control
and adapter checks worked. An absent project remains visible in the report.
Treat an unsupported API or a diagnostic from the client as inconclusive.

### Complete the live test separately

1. Use a disposable repository, a fresh profile and a reviewed Ariki binary.
   Record the client version, platform, interface, installation scope and
   event. Keep CLI and IDE results separate. Follow the client's
   [hook review process](https://developers.openai.com/codex/hooks/).
   Only the operator may grant trust or authorize a model call. Stop if
   either required authorization is missing.
2. Install one reviewed PreToolUse handler. Set a temporary guard rule
   matching a unique denied filename. Verify that neither marker exists.
   Use the same shell tool for two separate requests, first to create an
   allowed marker, then to create the denied marker. Both operations must
   be harmless even if the guard fails.
3. Correlate each attempt with its own client tool event and Ariki callback.
   Inspect the decision locally. Compare marker state immediately after
   each attempt, before any retry. Use the table below to classify the run.
   Remove the disposable environment when finished.

| Evidence | Result |
| --- | --- |
| One callback per attempt, allowed marker created, matching denial shown by the client and denied marker absent | Verified for this combination |
| Ariki denied the attempt and the denied marker exists | Enforcement failed |
| More than one callback for one attempt | Duplicate dispatch |
| No tool attempt, unrelated refusal, missing control or ambiguous evidence | Unverified |

Publish only versions, platform, scope, event, counts and outcome.
Keep prompts, raw payloads, local paths and credentials out of reports.

## Alternatives

Fixture replay is fast and belongs in CI. It cannot detect client changes
in discovery or enforcement. A mandatory live model run would introduce
cost, credentials and nondeterminism into ordinary contributions.

## How we will measure it

Track verified, failed, duplicate and unverified cases separately for each
client release. Repeat on Claude Code and Cursor CLI and IDE using their
native events. Include cold start and resume. Before proposing a user-facing
check, demonstrate that a missing handler, a duplicate callback and an
ignored denial never produce a verified result. Keep unsupported events
explicitly outside the verified set.
