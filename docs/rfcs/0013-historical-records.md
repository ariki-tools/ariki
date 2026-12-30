# 0013 Historical records and documentation drift

- Status: proposed
- Related to [documentation drift](0003-documentation-drift.md) and [issue 73](https://github.com/ariki-tools/ariki/issues/73).

## Motivation

An incident report records what happened at a point in time. Updating it every
time a linked file changes can erase evidence. A setup guide has the opposite
problem. Leaving its instructions unchanged after a behavior change can break
the next installation. Teams need a way to keep both documents in the same
repository with the drift gate enabled.

## Design

Keep existing behavior unless a repository opts in. Limit the effect to the
stale-document finding for an identified historical record. Continue checking
broken references, secrets and the rest of the change.

### Identify historical records

Allow a repository to declare historical directories under the gate settings.
For example, a project might use the following proposed configuration.

```toml
[gate]
stale_docs = true
historical_docs = ["docs/incident-reports/", "docs/decisions/archive/"]
```

Use literal, repository-relative directory prefixes with a trailing slash.
Reject absolute paths, parent traversal, empty components, wildcards, links,
the repository root and the entire documentation root. Match complete path
components. A directory named `archive-next` must remain outside `archive/`.
Do not infer history from a date, title or the name of an ADR directory.

The default is an empty list. Only existing regular Markdown files under
the declared directories qualify. Do not interpret frontmatter. Never read
a file through a symbolic link. Keep records in scope when
their paths cannot be verified.

Validate this option separately after parsing TOML. A bad value in otherwise
valid TOML must never reset other settings to their defaults. At session time,
report the invalid option and check every affected document as before. At
commit, push and CI boundaries, fail on an invalid proposed option. If only the
merge base or target policy is invalid, apply no exemptions and allow a repair.
An unparseable TOML file is a separate existing configuration error. This
proposal leaves the client's fallback for that error unchanged.

### Decide which trees to compare

Use a trusted merge target supplied by the integration or explicitly selected
for the review. For stacked work use the intended parent branch. Never infer
the target from the previous push to the topic branch. Find the unique merge
base of the target and the commit in the second column.

| Check | Commit | Proposed tree |
| --- | --- | --- |
| Session | HEAD | Working files in session scope |
| Stage | HEAD | Git index, including staged policy |
| Push | Pushed tip | Exact tree being pushed |
| CI | Reviewed tip | Checked-out commit tree |

Require the same declaration and record path at the merge base, target tip
and proposed tree. A declaration introduced on this branch cannot affect a
later commit or push on the same branch. Removing the declaration on either
side ends its effect. Check the policy even when it is outside the session's
file list. Never use unstaged changes to decide a staged exemption.

Without a trusted target, complete history and a unique merge base, apply
no exemptions. Local checks may be stricter when the target is unavailable.
A local pass may still fail in CI if the target moved or the local comparison
used a different parent. Show each exemption and its directory in local and
CI output. Keep source text out of the report. Kimün's independent checks
and score can still fail.

## Alternatives

A frontmatter status would require a separate opt-in and a defined parser.
Defer it. Defer formatting-only exemptions to a separate proposal as well.
Whitespace and comments can change Python indentation, YAML nesting, string
contents, build tags or compiler directives. Keep those changes in scope.

A blanket exclusion from the analyzer also hides broken links. Disabling
the gate loses feedback on current instructions. A model can help a person
review a change, but cannot establish semantic equivalence on its own.

## How we will measure it

Use synthetic histories with two guides and a historical record pointing to
one source. Check the following outcomes at session, index and range boundaries.

| Change | Expected review |
| --- | --- |
| Behavior changes with an established archived record | Both living guides |
| Broken reference in that record | Broken link reported |
| Policy changes or a document moves into an archive in the same change | All affected documents |
| A staged change plus an unstaged archive declaration | All affected documents |
| Earlier policy commit on the same branch | All affected documents |
| Missing or multiple merge bases | All affected documents |
| Archive sibling, linked file or removed declaration | Affected records remain in scope |
| Invalid proposed option in valid TOML | Session warns and checks all affected documents. Commit, push and CI fail. |
| Invalid base or target option | No exemptions. A repair can proceed. |
| Layout change in a linked source | All affected living guides |

Exercise invalid options through the real Stop hook. Run against stacked branches and linked worktrees. Require zero missed living
guides and zero missed broken references in the corpus. Compare gate time,
false positives and Kimün score against the same integration base.
