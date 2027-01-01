# 0015: Which reviews reached code used elsewhere?

- Status: proposed
- Scope: local research. No changes to commands, storage, gate decisions or defaults.

## Motivation

A panel of three agents reviews one change. Two packages each define `parse`.
How many reviews took place, and did any caller depend on the definition
that changed? Counting [reviewer responses](../../src/review/panel.rs)
answers the first question incorrectly. Matching names can mislead us about
the second. Report review volume, analysis coverage and evidence separately.

## Design

### 1. Count one review once

Start with an in-memory summary from one [review](../../src/review/mod.rs).
Generate a random run ID at entry. Attach each panel slot to that run.
A retry of the same slot replaces its pending result. A new invocation
starts another run. Count three responses as one review with three responses.
Show skipped, incomplete and completed runs separately. A failed agent leaves
a review incomplete even if the existing gate allows the change.

Resolve the requested target, actual comparison base and HEAD before analysis.
Keep their full object IDs in memory. For stacked changes use the immediate
target and require a unique merge base. Record which base the review actually
used. Start with clean checkouts. Recheck revisions and cleanliness after the
review. A changed ref, dirty tree, partial diff or failed Git query leaves
the association uncertain. Do not attach graph evidence to that review.
Never infer a revision from timestamps or earlier event rows.

### 2. Keep identities separate

| Scope | Identity and lifetime |
| --- | --- |
| Query | The flag `--checkout LABEL=PATH` labels one path for one report. A reused path may contain older activity. |
| Project | Assign a random local ID per clone in owner-controlled storage. Linked worktrees share it. Independent clones stay separate. |
| Worktree | Bind a separate random ID to the verified Git worktree registration. Retain it across a move only with verified continuity. Treat replacements and ambiguous moves as new. |
| Component | Within a monorepo, resolve each endpoint to a unique package in that revision. Overlapping or missing ownership stays unknown. |

Never use a label, remote URL or directory name as proof of shared identity.
Treat a rename as a possible move. Require an explicit mapping or stable
analyzer identity before carrying history across paths or package boundaries.

### 3. Explain the relationship

Extend [graph evidence](0001-code-graph.md) with three levels per candidate.

- `unknown` covers missing, stale, ambiguous or unsupported analysis.
- `candidate` means syntax or a name suggests a caller.
- `resolved` requires a typed analyzer to identify both endpoints and the
  actual reference in a matching snapshot. Verify language, package version,
  qualified symbol and signature. An installed index alone proves nothing.

Count distinct caller, relation and target tuples per snapshot. Label calls
and imports separately. For deleted definitions, describe dependencies in
the base. A surviving call needs independent evidence in HEAD. Neither
observation proves a runtime failure.

Keep repositories separate by default. A user may explicitly link two
local projects for one dependency. Require a locked consumer dependency
that identifies the producer revision and a resolved reference to its export.
Reject mismatched versions and identical names without that evidence.
Revoking the link stops comparisons. Never fetch or execute either project.

## Alternatives

Offer the summary for the current run without saving anything. This supports
private reviews and cannot produce historical trends. Only consider history
after a separate opt-in. Store one versioned row per run with opaque local
IDs, fixed outcome and coverage codes, counts and elapsed time. Exclude
paths, labels, revision IDs, symbols, source, prompts and answers. Return
aggregates only. Respect disabled telemetry, support deletion and leave
existing stats and review outcomes unchanged on storage failure.

## How we will measure it

Use synthetic panels, retries, concurrent worktrees, reused paths, moved
packages, overloaded names, stale indexes and linked repositories with
matching and mismatched versions. Require exact run counts, zero false
resolved links in negative cases and no raw identifiers in stored rows.

Report completed analyses over eligible reviews, then reviews with resolved
edges over completed analyses. Show unknown counts and sample sizes. Measure
precision and recall against labeled relationships by language. Compare
p50 and p95 review time with and without the summary on identical inputs.
Reuse existing analysis, make no extra model calls and keep indexing off
the hook path. These measures cannot establish how many defects were prevented.
