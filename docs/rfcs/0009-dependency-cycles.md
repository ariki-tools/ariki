# 0009: Stop new dependency cycles
- Status: proposed

## Motivation

Two modules that depend on each other are harder to change and test apart. The
health score does not measure this. Ariki itself scores 98.8 (A++) while
`km deps` reports 10 cycles among its files.

Agents add imports quickly. [OpenAI describes](https://openai.com/index/harness-engineering/)
checking dependency directions mechanically in a repository written by agents.
Kimün already reads the graph, so Ariki can compare it with the merge base.

## What the count hides

We measured Ariki at `5aad61a` with Kimün 0.53.0. The graph took under 0.1 s.

| Reading of the same graph | Cycles | Files in the largest |
| --- | --- | --- |
| Every Rust edge between files | 10 | 102 |
| Without edges between a module and its own ancestors | 6 | 3 |

Most of the first row is how Rust modules work. `mod child;` in a parent and
`use super::helper;` in the child form a cycle for Kimün. A two-file fixture
with only those lines reports one. Splitting a large file, which the complexity
gate encourages, would then fail this gate.

A count also misses regressions. A new tangled import among those 102 files
leaves the number at 10. **Do not gate on the number of cycles.**

## Design

Add `[gate] progressive_cycles = false`. When enabled, push and `ariki ci`:

1. Measure `km deps --format json` on committed snapshots of the merge base and
   HEAD, as progressive duplication does.
2. Drop edges between a module and its ancestors, in languages where the parent
   declares its children. Start with Rust. Keep every edge in other languages.
   Report how many edges were dropped.
3. Fail on each edge that is new since the merge base and lies inside a cycle.
   Name both files and the shortest way back.
4. Follow Git-detected renames so that a move is not a new edge.

```text
[km deps] new cycle: src/gates/push.rs → src/install/mod.rs → src/gates/push.rs
```

Inherited cycles never fail. Kimün leaves out type-only imports in TypeScript
cycles, and Ariki keeps that decision. An unresolved import, an unsupported
language or a missing Kimün is reported as incomplete, never as a pass.

The ancestor rule may belong in Kimün. Ask upstream first. Ariki should carry it
only if Kimün prefers to report the raw graph.

## Alternatives

- **Fail when the count grows.** Simple, but wrong in both directions above.
- **Declare allowed layers in the configuration.** More precise and more work
  for each project. Revisit it if teams ask for directions and not just cycles.
- **Add it to the score.** One number would hide which import to change.
- **Warn on edit.** Fast enough, but a half-finished refactor often has a
  temporary cycle. Start at push.

## How we will measure it

Test a clean project, inherited cycles, a new edge inside an old cycle, a module
split, a rename, a deletion and an unsupported language. Replay the history of
at least three projects in different languages and have a maintainer label each
report as useful or noise. Do not propose it as a default unless at least nine
of ten reports are useful.
