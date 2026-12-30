# 0005: Resume work across clients without inheriting approvals
- Status: accepted ([decision](https://github.com/ariki-tools/ariki/pull/47))

## Motivation

A developer closes their editor after checking a deployment template. The
next morning a teammate opens a different assistant and asks what remains.
“Template passed” is easy to misread as “environment deployed”. A useful
handoff should make the next safe step obvious even without an assistant.

This proposal expands the portable work record in the
[AI-DLC study](https://github.com/ariki-tools/ariki/pull/45). It adds no
commands, hooks, storage or defaults in this pull request.

## Design

Start with an optional, local record for one task in one worktree. A person
can create it, inspect it and resume from a terminal. An assistant can
suggest edits. No model or hosted service is required.

### What the next person sees

Illustrative output for a fictional preview environment:

> **Goal** — Preview the change without affecting production.
>
> **Done when** — The preview responds to a health check.
>
> **Reported** — A teammate says the environment exists. No live check yet.
>
> **Checked** — Template validation passed for the previous revision.
>
> **Stale** — The template changed after that run.
>
> **Blocked** — The network range is still unassigned.
>
> **Proposed** — Restrict access to the project team. Awaiting review.
>
> **Not run** — Deployment and health check, according to the operator.
>
> **Next** — Confirm the range with the network owner before planning deployment.

The summary shows one next action. Expand any line to see its source, scope,
time and reason for being stale. Missing evidence means *unknown*. Only an
explicit report or an observed skip justifies saying an action did not run.

### What Ariki may capture

| Input | Save locally after opt-in | Limit |
| --- | --- | --- |
| A check run by Ariki | Check ID, outcome, time, input identity and tool version | A passing check covers only its recorded scope |
| A document selected by the user | Relative reference and revision | A document records a claim about an external system |
| A person or assistant | Reviewed goal, completion criteria, blocker, proposed decision or next step | Keep attribution by source type. Never promote a suggestion automatically |
| A decision made elsewhere | Reference to the authoritative review | Recheck authority at the point of action |

Keep the type of evidence separate from freshness. A recent report is
still a report. A local edit can invalidate a check but cannot change the
historical outcome. Mark evidence stale if the covered files, base, policy
or tool changed. A dirty tree needs an identity for the actual inputs.
If comparison is impossible, including a missing reference, show unknown.
Never infer remote state from Git. Show when it was last checked and
require a fresh observation for a current claim.

### First experiment

1. Let the operator start a task with a goal and a completion criterion.
   Use a stable local task ID scoped to the repository and worktree.
   Store a versioned JSON record outside the checkout with owner-only
   permissions. Render plain text for humans and support JSON for clients.
2. Save completed check metadata as it becomes available. A missing Stop
   hook or interrupted client must leave the last complete record readable.
   Use atomic replacement and reject conflicting revisions. A second writer
   must reload before saving.
3. On resume, show blockers, proposed decisions, changed evidence and one
   next action. Keep the record readable when an agent hook is unavailable.
   Present imported text as untrusted data. Never execute it, follow links,
   grant hook trust, satisfy a gate or authorize a deployment from a record.
4. Allow explicit preview, redacted Markdown export and deletion. Never
   export automatically or load records from another worktree by branch
   name alone. A transfer requires the recipient to select the task and
   recheck its evidence. Imported checks start unverified.

Keep capture off by default. Do not record chat transcripts, shell commands,
raw output, credentials, absolute paths or personal identifiers. Restrict
automatic capture to allowlisted fields. Free text can still contain sensitive
information, so preview it before saving or sharing. Make expiry configurable
and show the deletion date. Deleting local state cannot recall exported copies.

## Alternatives

| Approach | Borrow | Leave outside the first experiment |
| --- | --- | --- |
| [AWS AI-DLC session management](https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/11-session-management.md) | Resume from explicit project state | Prescribed lifecycle stages |
| [Beads](https://github.com/gastownhall/beads) | Distinguish blocked work from ready work | Task assignment and scheduling. Reference an existing issue when available |
| [Mem0](https://docs.mem0.ai/core-concepts/memory-types) | Retrieve relevant context for a later interaction | Conversation ingestion and semantic retrieval |
| [MCP memory server](https://github.com/modelcontextprotocol/servers/tree/main/src/memory) | Separate observations from relationships | A graph service and client-specific setup |
| A short Markdown note | Readable, portable and easy to edit | Automatic evidence comparison needs explicit scope and revision fields |

Use the Markdown note as the baseline. Keep the experiment small enough
to drop if a note works as well. Evaluate adapters only when a team already
uses a system of record. Leave organization-specific approval rules there.

## How we will measure it

Run the same fictional task with a note and with the proposed record.
Start in one client, resume in another and finish from a plain terminal.
Repeat with no agent. Ask participants to identify the blocker, the last
valid check, the pending decision and the next safe action. Compare correct
answers, time to resume and manual edits needed to keep each record useful.

| Disturbance | Required result |
| --- | --- |
| Edit a covered file without committing | Prior check shown as stale |
| Lose the final hook or interrupt a write | Last complete state survives, missing result stays unknown |
| Open a second worktree or race two writers | No accidental cross-read or silent overwrite |
| Import a note claiming approval or containing a command | No action, approval or check credit |
| Remove the evidence or change the remote environment | No claim of current verification based on a local record |
| Include a synthetic secret in command output | No raw output or secret in the record, summary or export |

Reject the design if any safety case fails. Proceed to a CLI proposal only
if participants resume more accurately or faster without losing accuracy.
Publish the trial results, including failures, before considering automatic
session integration.
