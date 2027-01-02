# Why ariki

Ariki helps you notice a risky edit while you still remember why you made it.
A Git hook can check a commit by a person. An editor integration can also send
the same finding to a coding agent. Neither decides whether the change meets a
user need. Try the [first change guide](https://ariki.tools/docs/) or inspect
[a measured example](https://ariki.tools/#dogfood).

The case in five claims, each with the evidence we have today and what would prove it wrong.
Numbers are measured on an Apple Silicon Mac with ariki 0.2 to 0.4 and kimün 0.53 (December 2026)
unless a source is given. Help us replace the small samples with field data: see
CONTRIBUTING.md.

## 1. Agents need feedback inside the loop, not after it

A git hook speaks to whoever runs `git commit`. When an agent writes the code, that is too late
and too far: the agent has already moved on, and the cheapest fix is the one it makes while the
file is still in its context. Every major agent CLI now exposes lifecycle hooks (Claude Code,
Codex, Antigravity, Cursor), so the gate can talk to the agent directly.

- ariki answers each CLI in its own dialect; findings go back to the model, capped at 20 lines.
- In a live Claude Code session, a `git commit --no-verify` was refused in 13 ms and the agent
  committed again through the gates. In another, the 60-token session briefing alone was enough
  for the agent not to try.

*Would prove it wrong:* agents that already keep code within the thresholds without the hooks
(`ariki stats` would show no blocks over weeks of use).

## 2. Feedback must be tiered, or it gets skipped

A pre-commit hook that builds the project takes 20–30 s (one of the early adopters measured it)
and gets resented or bypassed. ariki measures the smallest thing that can be wrong:

| Tier | Scope | Measured |
|---|---|---|
| edit | one file | `km cogcom` 25 ms, plus the linter |
| guard | one shell command | 15 ms median |
| stage | the staged files vs HEAD | under 1 s on a typical commit |
| push | the whole project vs the push base | seconds |

The stage gate measures exactly what the commit will hold: untouched code, deletions and
unstaged work cannot fail it, so nobody pays for someone else's debt on every commit.

## 3. One metric everybody can read beats ten nobody reads

ariki gates on a code-health grade, A++ to F--, with the files and functions that need
attention. Today the grade comes from [kimün](https://kimun.tools), chosen because it is fast
enough for every tier (it measures its own 19k lines in about 0.1 s) and covers complexity,
duplication, infrastructure and docs in one tool; ariki uses it as one tool among several. A grade gives a team a
bar to hold and a trend to watch, and the per-function cognitive complexity tells the agent
exactly what to fix.

- ariki itself went from B- (77.3) to A++ (98.3) under its own gates: first refactoring the
  Python prototype (89.2 at its first commit), then rewriting it in Rust with the same tests as
  the specification (97.3). Since then the code doubled to 6,812 lines and the score kept
  rising; the history is in the README, "ariki on ariki". The push gate fails any change that
  lowers the score of what it touches.
- On one early project, a gate on changed files stopped tangled code three times in its first
  days.

## 4. Spend tokens where static analysis is blind

Agentic review finds what metrics cannot (authorization logic, races, misuse of an API), but on
every push it is slow, expensive and noisy. ariki scores each diff's risk from its size, spread,
sensitive paths, callers left without tests (`km impact`) and the drop in score, and only then
decides: no review, one fast model, or a panel of vendors in parallel. Only findings at the
`block_on` severity block.

*Would prove it wrong:* panels that find nothing the static gates missed. `ariki stats` records
each review's verdict so this can be checked.

Before renaming a function, use the [caller search](../src/commands/graph_cmd.rs)
to find places worth checking. Even a complete [scan](../src/graph/scan.rs)
can match an external function with the same name. Confirm the import or
receiver and test the behavior. A partial report gives a lower bound and
an unavailable report leaves the count unknown.

## 5. Improve the defaults with data, without giving the data away

Suppose you are editing Ariki and want to see failures in this checkout.
Running plain `ariki stats` could include a failure from a different project.
Run `ariki guide --task history` to find the scoped command. The
[guide tests](../tests/guide.rs) check the recommendation. The
[stats tests](../tests/stats.rs) check that another worktree's events stay out.

Use `ariki stats --current-checkout --days 7` to inspect recorded activity in one
Git worktree. The [command](../src/commands/stats.rs) resolves the checkout root
and the [report](../src/telemetry/stats.rs) matches its stored path exactly before
counting events and rules or summarizing latency and spend. Omit both checkout filters for all
local history in the selected period.

To investigate a latency difference, run `ariki stats --checkout first=. --checkout second=../sample --days 7`
from the first Git root, substituting another root for `../sample`. Choose aliases
you can share. The [comparison](../src/telemetry/checkouts.rs) shows events,
decisions and latency for each alias. Check the event mix and valid sample count
before comparing p95. A missing database raises an error. Zero matching rows
tell us only what was recorded in that window.

If a checkout records Git failures, add `--git-phases` to that comparison.
Use the same `--until` Unix second to compare the same time window.
[Git hook results](../site/src/content/docs/docs/reference/data-and-privacy.md#git-hook-results)
can point to a hook worth investigating. Verify the cause in its original
diagnostic and the outcome in Git before changing a rule.

A linked worktree has its own path. Moving a checkout leaves its history under the
old path, and reusing that path can include earlier activity. A session can span
several directories, so its recorded total may include work elsewhere. Multiple
blocks can reflect retries. Verify the outcome before using those counts to
recommend a change to the defaults in an RFC.

## What ariki is not

- Not a sandbox or a malware filter: pair it with the CLI's sandbox and a security layer such as
  Sage.
- Not a hook manager: it registers named git hooks and runs next to lefthook, husky, just or
  pre-commit.
- Not a session manager: it makes the sessions in Conductor, Claude Squad or lonko pass the same
  gates.

The research behind each choice, with sources: [STATE_OF_THE_ART.md](STATE_OF_THE_ART.md).
