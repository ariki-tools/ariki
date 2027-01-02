# Ariki roadmap

A first-time contributor should understand why a check failed and what to do next. A team adopting Ariki should be able to verify the same result in a terminal, an editor and CI. See [who Ariki serves](docs/architecture/vision.md) and the [installation guide](README.md).

## Available in 0.15.1

- [Local test queues](src/resources/README.md) share slots across worktrees on macOS and Linux. Each caller opts in with `ariki run --resource tests -- <program> [args]` under the same OS account.

- [Hook diagnostics](docs/rfcs/0006-hook-outcomes.md) separate hook failures from policy decisions. The optional Node.js observer pairs events for one Codex thread. A successful observation alone cannot prove enforcement.
- [Progressive health](docs/PROGRESSIVE_QUALITY.md) compares score, complexity and maintainability independently. Opt in to each measure and keep the absolute targets visible.
- Push checks and `ariki doctor` warn when a project with recognized source files has no test command configured. Review the suggestion before enabling it.

- [Progressive duplication](https://github.com/ariki-tools/ariki/issues/54) compares a branch with its merge base. New duplicated lines can fail even when the overall ratio falls. The default ceiling remains 5% and independent Kimün limits still apply.
- [Progressive RuboCop](https://github.com/ariki-tools/ariki/pull/60) compares findings within their class and method. It is opt-in and the full project lint command still runs.
- [Strict CI](https://github.com/ariki-tools/ariki/pull/59) requires fresh evidence. A missing required scanner can leave a local run incomplete even when it exits successfully. Use `ariki ci --strict --json` in automation. Check every `unavailable` step, even when health fails. Blank optional commands are skipped and blank entries in `ci.steps` fail.

See the [changelog](CHANGELOG.md) for configuration and upgrade notes.

## Proposed order of work

### First, prove what the client and guard actually did

- Continue [hook verification](https://github.com/ariki-tools/ariki/issues/50).
  Run one allowed and one blocked action in a disposable profile. Record
  discovery, trust, dispatch and enforcement independently for each client.
  A paired event alone cannot establish which rule stopped an action.
- In parallel, compare shell parsers using the [offline corpus](docs/rfcs/0011-shell-analysis.md).
  The first milestone is a reviewable comparison of command boundaries
  and decisions. Keep the current guard in production. An approved design,
  a measured performance budget and adapter tests must precede enforcement.

### Next, remove avoidable friction without hiding missing checks

- Reproduce [unmatched Biome inputs](https://github.com/ariki-tools/ariki/issues/72)
  for excluded-only, mixed and invalid sources. Distinguish intentional
  exclusions from a missing tool, bad configuration or genuine lint failure.
- Separate [historical records and formatting changes](https://github.com/ariki-tools/ariki/issues/73)
  from current documentation. Verify that a behavior change still requires
  its guide to change. Keep an active guide linked to a historical note in the tests.
- Evaluate [review reuse before a push](https://github.com/ariki-tools/ariki/issues/71)
  with a slow synthetic reviewer. Change the base, target, policy or reviewer
  independently and require new evidence. Do not reuse approvals as review evidence.
- Agree on [language selection](docs/rfcs/0007-language-profiles.md) before
  changing installation defaults. Test scoped lint and coverage on projects
  with existing debt. Keep the test queue opt-in while clients are evaluated.

### Later, expand analysis where evidence is sufficient

Evaluate [unreferenced symbols](https://github.com/ariki-tools/ariki/issues/74)
as advisory findings first. Exercise public entry points, dynamic calls and
missing or stale indexes. A missing reference alone cannot prove dead code.
Keep handoff, cycle detection and proof of fixes independent of parser selection.

## Acceptance criteria by workstream

These are proposals. Each row describes a result a contributor can verify.

| Work | First useful result | Evidence or dependency |
| --- | --- | --- |
| [Hook reliability](https://github.com/ariki-tools/ariki/issues/50) | Identify the handler, scope, trust state and outcome. Show unknown when evidence is missing. | [Disposable client](docs/rfcs/0004-live-hook-verification.md) with one allowed and one denied action. Distinguish an intentional denial from an internal failure. |
| [Language profiles](https://github.com/ariki-tools/ariki/issues/51) | Explain the tools selected for each directory before installing anything. | Review the [profile proposal](docs/rfcs/0007-language-profiles.md) and compare the preview with a simulated installer. Agent settings alone must not install language tools. |
| [Lint selection](https://github.com/ariki-tools/ariki/issues/52) | Preserve scope-aware comparison when profiles arrive. | A progressive rule cannot enable a disabled tool or directory. Test excluded and unreadable files separately. |
| [Required checks](https://github.com/ariki-tools/ariki/issues/53) | Verify which evidence is still valid after a change. | Vary the base, policy and tools independently. Distinguish skipped, unavailable, failed and passed checks. |
| Proven fixes | Show that a new test fails on the old code and passes on the fix. | Review the [proposal](docs/rfcs/0008-prove-a-fix.md). Accept no false proof from a build error or a broken environment. |
| Dependency cycles | Name each new import that closes a cycle, without failing on inherited ones. | Review the [proposal](docs/rfcs/0009-dependency-cycles.md). Splitting a Rust module must not count as a cycle. |
| Existing projects | Evaluate coverage on changed executable lines. Report missing or stale coverage as unknown. | Compare a clean project, unchanged debt, an improvement and a regression hidden by unrelated growth. Keep absolute goals visible and security checks strict. |
| [Knowledge quality](docs/rfcs/0012-knowledge-quality.md) | Check the decisions in both guard references against independent expectations. | Run the offline experiment. Measure task completion separately for people and agents before proposing new gates. |
| First-time contributors | Explain a failure in plain language with the affected location, a safe next step and a reproducible check. | Verify that a contributor can diagnose the problem without an AI account and that structured output agrees. |
| [Cross-client handoffs](https://github.com/ariki-tools/ariki/issues/55) | Distinguish local verification from deployment and reject stale results. | After [outcome attribution](docs/rfcs/0006-hook-outcomes.md), test the [handoff proposal](docs/rfcs/0005-session-handoff.md) without transferring commands, credentials or approvals. |

## Working in parallel

Hook diagnostics, profile design and verification of released checks can proceed independently. Agree on the selection contract before integrating profiles with lint. Coordinate shared configuration, CLI changes and release notes through the [coordination guide](docs/architecture/governance.md).

Before a stable release, demonstrate a clean install and an upgrade, a repository with inherited debt, a mixed-language repository and a contributor working without an agent. Publish measured results and list unsupported cases.

[Earlier roadmap and deferred ideas](https://github.com/ariki-tools/ariki/blob/8860bbd/docs/ROADMAP.md)
