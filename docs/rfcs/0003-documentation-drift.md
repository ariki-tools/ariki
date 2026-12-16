# 0003 Documentation drift
- Status: proposed

## Motivation

A valid link can point to a guide that still describes the previous behavior.
Contributors need feedback before a push, including when they work without an agent.

## Design

Opt in with `gate.stale_docs`. Reuse the documentation section of kimün impact
reports. Check the session scope, staged patch or committed range at each boundary.
Block declared and referenced documents left behind. Keep co-change suggestions
advisory. Ariki enables it locally. Hosted CI adoption is a separate step.
Projects with existing configurations retain their defaults.

## Alternatives

A repository-wide history check can block unrelated edits. A model can suggest
a rewrite but cannot certify correctness. Keep historical audits separate and
leave semantic verification to reviewers.

## How we will measure it

Exercise a stale guide with and without a linked update through Stop, real Git
hooks and local CI. Include unstaged edits, malformed input and missing tools.
Check that tracked policy and Markdown edits cannot make the stage use the wrong inputs.
Compare project scores and monitor false positives before considering wider use.
