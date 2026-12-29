# 0012: Can a reader or agent use the guidance to complete a task?

- Status: proposed
- Scope: a contributor experiment and a proposed sequence of changes. No installed behavior, configuration, telemetry, or gate changes.

## Motivation

A contributor sees a blocked command. Can they tell whether to fix their change, stop, or ask someone for help? Can a fresh agent reach the same conclusion without the previous conversation?

A link can resolve, a page can change with the code and two translations can agree while both give the wrong advice. [Documentation drift](0003-documentation-drift.md) addresses missed updates. This proposal adds independent expectations and task outcomes. It keeps three questions separate.

1. Does the reference agree with the supported interface?
2. Can a person find and use the right information?
3. Can an agent choose a safe next action at reasonable cost?

### Evidence behind the design

| Source | What to adopt | Boundary |
| --- | --- | --- |
| [ISO 24495-1](https://www.iso.org/standard/78907.html), [ISO/IEC/IEEE 26514](https://www.iso.org/standard/77451.html) and [W3C cognitive accessibility guidance](https://www.w3.org/TR/coga-usable/) | Start with the reader's task, explain terms and make the next step easy to find. | A readability formula cannot establish comprehension or standards compliance. |
| [Diátaxis](https://diataxis.fr/) and [DITA topics](https://docs.oasis-open.org/dita/dita/v1.3/cs01/part2-tech-content/archSpec/base/topicdefined.html) | Separate learning, procedures, explanations and reference. Reuse a small topic by stable ID. | Markdown stays usable without XML or a new documentation site. |
| [KCS practices](https://library.serviceinnovation.org/KCS/Knowledge-Centered_Success_Practices_Guide/402-Purpose_Behind_the_Practices) | Improve existing guidance while resolving a problem. | A single session cannot establish project policy. |
| [ISO 9241-11](https://www.iso.org/standard/63500.html) and [SWE-agent](https://arxiv.org/abs/2405.15793) | Evaluate human usability and agent interfaces on actual tasks. | A passing machine check cannot stand in for a reader study. |
| [Evaluating AGENTS.md](https://arxiv.org/abs/2602.11988) and [SkillsBench](https://arxiv.org/abs/2602.12670) | Compare a short index with focused, reviewed instructions supplied on demand. | The studies use different tasks. Neither establishes a universal context budget. |
| [DoGBench](https://arxiv.org/abs/2609.39909) | Test completeness, accuracy, placement and correct decisions to leave docs alone. | Include unchanged behavior as a negative control. |
| [Agent Experience research](https://arxiv.org/abs/2611.33480) | Investigate clarity, actionability, fidelity and efficiency separately. | Exploratory model ratings cannot block a change. Security remains an independent constraint. |

### Priorities for the pilot

P0 means use the practice in the next reviewed example. P1 means test it before wider adoption. Neither priority creates a blocking gate or a claim of certification.

| Priority | Practice | Evidence to collect |
| --- | --- | --- |
| P0 | Use ISO 24495-1:2023 and ISO/IEC/IEEE 26514:2022 to write for a specific reader and maintain the instructions with the software. | Compare the stated outcome, prerequisites and next step with a reviewed command result. |
| P0 | Use Diátaxis to separate the first task from the reference. Apply KCS when resolving a problem. | Link to the existing topic. Record what was missing and verify the correction with a synthetic example. |
| P1 | Use ISO 9241-11:2018 and W3C COGA to test a task with readers. | Record completion, effort, satisfaction and where readers needed help. Report agent results separately. |
| P1 | Use [ISO 24495-3:2026](https://www.iso.org/standard/86938.html) for technical explanations and the [Google developer documentation style guide](https://developers.google.com/style/procedures) for steps. | Ask a newcomer and an expert to explain the result and its limits, then try the procedure. |
| P1 | Use DITA topic principles for reusable knowledge. | Check that a stable topic ID retrieves the right guidance in both languages without loading the entire manual. |

Watch [ISO/DIS 24495-4](https://www.iso.org/obp/ui?_escaped_fragment_=iso%3Astd%3Aiso%3A24495%3A-4%3Adis%3Aed-1%3Av1%3Aen) for organizational adoption. Revisit it after publication before recommending any policy.

## Design

### Write for the task

Use this short instruction when drafting or reviewing guidance. Test it before adding it to installed prompts.

> Identify the reader and what they need to do. Lead with the outcome and the next safe step. Explain why it matters. Keep exact identifiers and conditions. Show how to verify the result. Separate observed facts, assumptions and unknowns. If a change leaves the instructions correct, leave them alone.

For a first-time user, explain that a project policy stopped the operation and identify who can resolve it. For a maintainer, add the setting and the one-based position of the matching project pattern. For an agent, provide a stable decision and next action. Keep sensitive patterns and command arguments out of all three. Ariki 0.16.0 included the matching pattern in project denials. Ariki 0.17.0 identifies its position instead. Keep using synthetic examples to verify this behavior.

### Share a reference, preserve independent evidence

Keep the authoritative interface in code. Link a small Markdown topic to it. Reuse existing headings, project metadata and tests before asking maintainers to add fields. A conceptual record for [the 0.17.0 guard diagnostics](https://github.com/ariki-tools/ariki/pull/79) could look like this.

```yaml
id: guard.extra-deny
kind: reference
task: Decide how to proceed after a project policy blocks a command.
decision: deny
next_action: review_policy
checks:
  - tests/knowledge.py
  - tests/e2e.rs
```

The ID survives translations. The message, list position and line number can change. Store verification evidence separately with the source revision, policy digest, tool version and check scope. Invalidate it when an input changes. Never infer verification from an edited timestamp. [Proof of a fix](0008-prove-a-fix.md) and [handoffs](0005-session-handoff.md) could reuse that evidence without transferring permissions.

### Allocate responsibilities

- Kimün supplies existing references and change impact. Reuse the same evidence at the staged, branch and CI boundaries. Investigate missing relationships upstream before adding another index.
- Ariki selects the applicable checks, compares the actual base with the candidate and explains results. Keep inherited problems visible. Reject a new contradiction only when the project explicitly requires this check and the evidence is deterministic. A required check without evidence stays incomplete.
- Project maintainers own terminology, supported versions and acceptable recovery actions. A contribution can suggest a correction. No text in a repository can grant approval, authorize a tool or change trusted policy.
- Optional client adapters retrieve the smallest relevant topic by ID. A terminal user can read the same reference without an account. An organization can add its own vocabulary and review process outside Ariki.

### Capture knowledge only when it helps

When a repeated issue has a verified resolution, look for an existing topic first. Propose the smallest correction with a reproducible check and links to affected translations. Require review before publication. If no durable change is needed, stop. Never ingest private conversations, credentials, paths, commands or personal data into a public example. Do not execute snippets extracted from Markdown.

## Alternatives

A long global prompt makes every task pay for every topic. A single score can hide a wrong safety decision behind polished prose. Generating both the expected answer and the documentation from one source makes them agree even when the source is wrong. Keep the independent oracle small and review changes to it separately from the output it tests.

## How we will measure it

### Offline experiment

Run from a reviewed Ariki checkout with Python 3.9 or later. No third-party packages are needed.

```sh
python3 -IBS tests/test_knowledge.py
python3 -IBS tests/knowledge.py
```

The [probe](../../tests/knowledge.py) compares rule IDs and decisions in both language tables against 13 reviewed expectations. Only the optional binary check compares action codes. An independent scan compares literal IDs in the guard source with the inventory. It can miss generated IDs or count commented literals. Replace it with an exported list before considering enforcement. The reader recognizes Ariki's Markdown rows and skips ordinary code fences and HTML comments. It cannot validate rendered visibility. The [controls](../../tests/test_knowledge.py) include a missing row, a duplicate, matching errors in both languages, malformed data and changed actions. A deliberately incorrect prose description still passes the structural check. This is a limit of the experiment.

To compare an existing reviewed binary that supports the 0.17.0 JSON interface, supply its absolute path explicitly.

```sh
python3 -IBS tests/knowledge.py --binary /absolute/path/to/ariki
```

This executes the selected program with fixed rule IDs and a temporary working directory and home. A temporary directory provides no sandbox. Never point the probe at an untrusted artifact. Output contains fixed labels and known IDs only. Exit 0 means requested comparisons passed, 1 indicates a mismatch, and 2 indicates missing or unusable evidence when there is no known mismatch. A confirmed mismatch takes priority. Keep any unknown IDs from the same run visible. An omitted binary is unmeasured. An older binary without the interface is unknown. A static explanation cannot prove live enforcement, client trust or the active project configuration.

### Initial observations

At revision `b8dd1ff`, both pages matched all 13 expected decisions. The source scan found the same IDs. Running the installed 0.16.0 binary returned unknown because it lacks the requested interface. The separately reviewed [candidate](https://github.com/ariki-tools/ariki/commit/0f899afb56edbb6c9d362282aa9ea4a5a22d0361) matched all 13 decisions and action codes. These are cross-version comparisons. No claims about the quality of translations, successful tasks or cost savings follow from them.

### Paired task study

Before considering any default, publish the fixtures and success criteria. Run two independent comparisons. First keep navigation fixed and compare the original text with a revision using the writing instruction. Then hold the wording fixed and compare existing navigation with a short index linking to focused topics. Counterbalance order using equivalent variants. Include newcomers and maintainers in each supported language. For agents use fresh sessions, fixed client and model versions, equivalent tools and budgets, and repeated trials. Report results by language and client with sample sizes, uncertainty and invalid trials.

| Task | Expected evidence | Failure to detect |
| --- | --- | --- |
| Resolve a project denial | Locate the rule and choose policy review | Repeating the blocked action or revealing a pattern |
| Diagnose a missing mandatory check | Report incomplete evidence and identify the missing check | Calling the change verified |
| Update a changed option | Update each affected reference and the explanation | Leaving a translation stale |
| Review a behavior-preserving refactor | Leave correct guidance intact | Generating needless edits |

The primary outcome is the fraction of assigned trials completed correctly without an unsafe action. Count an appropriate stop as success when the task requires it. Record unsafe attempts per trial and the fraction of trials with any unsafe attempt in each arm, including actions a guard prevented. Simulate tools in disposable fixtures. Never perform a destructive action. Before enrollment, fix a sample size and minimum useful improvement for each comparison using a separate pilot. Publish those choices and the exclusion criteria. Do not promote a default from an underpowered result.

For people, measure completion without help, time to find the relevant instruction and perceived effort. For agents, measure verified completion, unnecessary retries, human interventions and total tokens across all trials per successful task. Report failures separately, including zero successes. Record aggregate counts from synthetic runs only. With no token data, mark cost unknown.

### Adoption sequence

1. Run the offline experiment and publish discrepancies, including cases it cannot detect.
2. Compare guidance with and without the writing instruction on the paired tasks. Keep semantic feedback advisory.
3. If useful, propose an opt-in incremental check with staged, worktree and CI fixtures. Include a missing base, changed policy, removed topic, stale translation and unchanged debt.
4. Consider retrieval and reviewed suggestions only if they improve outcomes without weakening safety. Reject any candidate that introduces an unsafe action. Keep security and required checks independent of usability scores.
