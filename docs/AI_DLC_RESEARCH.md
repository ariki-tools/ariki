# What Ariki can learn from AWS AI-DLC

Research note · 22 December 2026 · Open for discussion

**Start by proving that a real client enforces a hook decision.** Then make it
possible to tell whether a review still covers the code about to ship. Both
improvements help a solo developer and a team with required checks. Neither
requires everyone to follow a prescribed development process.

This is a design comparison of [Ariki 0.8.0](https://github.com/ariki-tools/ariki/tree/3f1ea5e)
and the [AI-DLC source and guides](https://github.com/awslabs/aidlc-workflows/tree/94a2a3a8a00982c98f10500d2658f598b2e582a7).
The [AI-DLC 2.12.0 release notes](https://github.com/awslabs/aidlc-workflows/releases/tag/v2.12.0)
describe what shipped. Its development branch also contains later changes.
We reviewed the published designs without running a comparative benchmark.
The experiments below are proposals. They carry no release dates or new defaults.

## Where the two approaches meet

Consider a bug reported in one editor, fixed in another and reviewed by a
person using only Git. AI-DLC keeps the goal, decisions and remaining work
together across those transitions. Ariki can check the actual changes at
edit, stop, commit, push and CI boundaries. A passing build alone cannot
tell the reviewer whether the original bug was reproduced or whether a
later edit invalidated the review.

| Question | What AI-DLC offers | What Ariki can build on |
|---|---|---|
| Did the client apply the decision? | [Client-specific setup][codex] and [live release checks][release] | [Hook health](../src/wiring/health/report.rs) separates simulated calls from observed activity. Unavailable history can indicate unsafe storage or contention. Run `ariki stats` to check storage before interpreting gaps. [Codex inventory](../src/wiring/health/codex.rs) compares direct commands by position in a current snapshot. The local handler supplies its configured timeout. Only a client can confirm a timeout occurred. Missing `command` limits trust evidence to the slot. A different command leaves discovery and trust unknown. The [offline report](../src/wiring/health/codex/outcomes.rs) separates reported failures from policy blocks. The [stream reader](../src/wiring/health/codex/outcomes/stream.rs) requires synchronous start and completion pairs from one thread. In Codex 0.179.0, [IDs can recur](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/hooks/src/engine/mod.rs#L281-L288) after completion. The dispatcher and runner [sample time separately](https://github.com/openai/codex/blob/rust-v0.179.0/codex-rs/hooks/src/engine/dispatcher.rs#L88-L110). The [example client filter](../examples/codex-hook-feed.mjs) discards conversation messages. Its `active()` flag indicates whether the feed can still accept writes. Check the reader’s exit status separately for rejected input. Its [stream tests](../tests/codex-hook-feed.mjs) exercise buffered Unicode data and a disconnected observer during `just test`. The [optional Node observer](../examples/codex-observer.mjs) collects one thread and discards interrupted reports. An OS failure to allocate pipes makes diagnostics unavailable without interrupting the client. Cleanup only signals a child with a positive process ID. The observer replaces synchronous launch errors with a generic diagnostic. Verify enforcement with a live check. |
| Is the review current? | [Review evidence tied to source changes][audit] | [Policies](policy.md) already report base, head and check identities. [CI caching](../src/ci/cache.rs) keys on tree, base, effective policy and installed scanners. Strict CI and signoff require fresh evidence. A human review has its own scope and lifetime. |
| What should happen next? | [Profiles][profiles] select stages and depth. [Work records][intents] survive a [change of session][resume]. | [Guide](../src/commands/guide.rs) uses the requested task and Git state to recommend one action. On resume, resolve conflicts and check pending changes first. A clean checkout still requires an independently chosen base to compare a CI report or run fresh checks. [Risk assessment](../src/review/risk.rs) selects review depth from Kimün results, ignoring its warnings. The [session baseline](../src/session.rs) helps identify pending changes. It cannot identify the author, recover the goal or prove that earlier edits survived a commit or restore. |
| Who defines the rules? | [Sensors][sensors] connect checks to stages. [Team memory][learning] can retain corrections. | Ariki has built-in tools, project preferences and separately provisioned [required checks](policy.md). Keep these authority levels distinct. |

## Test first

### 1. Verify the client, including the negative case

The [Codex guide][codex] describes project and hook trust. The [Cursor guide][cursor]
describes how project discovery affects hooks. These are possible explanations
for missing events. Establish the cause separately for each client and version.

* Keep the fast, offline adapter tests on every change. Run a separate,
  opt-in live test for each supported client before claiming compatibility.
  Record CLI and IDE results separately, even when they share configuration.
* In a disposable repository and isolated profile, use a known fixture and
  a fresh run identifier. Observe a permitted write to a marker file. Request
  a second harmless write that the fixture policy denies. Verify the matching
  hook decision **and** that the second marker is absent. A missing marker
  alone could mean the client never tried.
* Distinguish registration, simulation, observed dispatch and verified
  behavior. Report missing trust, unsupported events, timeouts and skipped
  runs separately. Leave trust decisions to the operator. Never run hooks
  discovered in an arbitrary checkout as part of diagnosis.
* Repeat after a client upgrade, a changed hook definition and a session
  restart. Exercise duplicate user and project registrations. Record only
  client version, platform, event, scope, result and duration locally.

**Success criterion.** A disconnected adapter, a duplicate dispatch and a
client that ignores a denial produce three distinguishable failures.
A client without a live run remains unverified. Publish the tested matrix
alongside the release and keep Git and CI usable without an agent.

### 2. Detect stale reviews

Start with a review of the complete change. Record the reviewed base and
tree, policy and tool identities, result, scope and evidence origin. Compare
them at the next delivery boundary. Keep a machine check separate from
human approval. An editable local record cannot grant authority.

**Experiment.** Review a fix, edit a covered file, then change only the
policy. Both changes must invalidate the earlier result. Also test a rebase
with an identical final tree but a different base, and a missing report.
Show which input changed and which check needs another run. If a required
check lacks valid evidence, rerun it or stop at the enforcing boundary.
Only reuse narrower reviews once their dependencies can be established.
Measure missed invalidations and unnecessary reruns separately.

## Adapt later

| Borrow | Smallest useful experiment | What would justify keeping it? |
|---|---|---|
| A portable work record | Keep a local goal, acceptance criteria, decisions, open questions, next action and evidence references. Scope it to the worktree and a stable task ID. Let a person read it without an agent. | Start in one client, resume in another and finish in a terminal without losing a pending decision or importing an approval. |
| Adaptive guidance | Offer one next step. A small fix starts with a failing example. A refactor needs a behavior comparison. A sensitive change adds targeted review. Explain why the suggested depth changed. | New users can finish a simple fix with fewer prompts. Calling sensitive work a quick fix never removes a required check. |
| Stage-specific checks | Extend the existing policy mechanism with scope and timing only when an existing gate cannot express the requirement. Keep executable selection with the trusted operator. | Two unrelated projects can use the same engine with different policies and no organization-specific code in Ariki. |
| Learning from corrections | Offer a reviewable rule or regression test after a repeated correction. Show its scope and allow rejection. Keep project rules separate from personal preferences. | An accepted correction prevents a repeat. A rejected suggestion, transcript or repository file cannot silently change permissions. |
| Cross-repository work | Link independently reviewed changes and one integration test, following the [multi-team release example][teams]. | Two repositories pass separately but break a shared contract. The integration check catches it without taking over either merge process. |

## Leave out

* **Mandatory stages, named agents and approval at every step.** Additional
  process needs a demonstrated benefit. A first-time user should still be
  able to run `ariki guide` and work without an AI account.
* **A second hook installer or a bundled workflow engine.** Preserve a single
  owner for each check. When another tool already runs it, make that ownership
  visible and test coexistence. Keep any future integration optional.
* **Automatic trust, permanent chat logs and self-approved rules.** Persist
  only what the next person needs. Separate suggestions from enforceable
  policy and avoid collecting prompts, source or credentials in diagnostics.
* **A session manager or central merge controller.** Leave scheduling,
  organizational roles, domain-specific decisions and release authority with
  existing tools and teams. Ariki can verify evidence independently.

Before changing the hook protocol, stored data, configuration or default
gates, take each proposal through the [RFC process](rfcs/README.md).
Start with the live test matrix. It can expose integration failures before
any new workflow relies on a hook.

[release]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/DEVELOPERS.md
[codex]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/harnesses/codex-cli.md
[cursor]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/harnesses/cursor.md
[audit]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/10-state-and-audit.md
[profiles]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/workflow-profiles.md
[intents]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/03-spaces-and-intents.md
[resume]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/11-session-management.md
[sensors]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/harness-engineering/06-sensors.md
[learning]: https://github.com/awslabs/aidlc-workflows/blob/94a2a3a8a00982c98f10500d2658f598b2e582a7/docs/guide/09-rules-and-the-learning-loop.md
[teams]: https://github.com/awslabs/aidlc-workflows/releases/tag/v2.12.0
