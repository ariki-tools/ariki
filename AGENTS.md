# AGENTS.md

## What this is
Ariki keeps code quality at its best while agents write it: tiered quality gates, guardrails
and observability for coding agents (Claude Code, Codex, Antigravity, Cursor) and git. It
orchestrates existing tools (kimün for code health, linters, gitleaks, the project's tests) and
respects each repository's own setup (`src/project/`). Rust, one binary.

## Commands
Tasks live in the justfile (`just --list`).
- Test (all / one): `just test` / `cargo test guard`
- Lint and format: `just lint` · `just fmt`
- Install this checkout: `just install`
- Health: `just health` (the project holds A++; the push gate enforces it)
- The whole CI, locally: `just ci`

## Checking the guard reference

When a guard decision changes, exercise the behavior with Rust tests and
review the expected decisions in tests/knowledge.py. Explain the next safe
step in both languages. The [knowledge experiment](docs/rfcs/0012-knowledge-quality.md)
compares documentation with reviewed expectations and scans the source for
rule IDs only. Run `python3 -IBS tests/test_knowledge.py` and
`python3 -IBS tests/knowledge.py`. A pass cannot establish runtime behavior
or reader comprehension.

Run `cargo test --test knowledge_check` for the [knowledge command](src/commands/knowledge.rs).
The integration suite pipes both translated guard references into the candidate with `knowledge check --json` on Linux and macOS.
Keep the independent Python expectations separate from the installed catalog.
Run `cargo test --test knowledge_reference` for explicit project tables. Keep this
mode independent of the built-in catalog. Test both output formats with synthetic
values, incomplete references, reordered translations and a changed action.

## Testing Biome exclusions
Run `cargo test --lib tool::biome` with Biome 2.3.11 on PATH to exercise the real CLI.
Check excluded files alone and together with missing, oversized and invalid files.
Keep the explanation separate from the knowledge checks in both assistant guides.

## Testing task guidance

Run `cargo test --test guide --test stats`. Exercise the [guide](src/commands/guide.rs)
in disposable checkouts. Check the default against `--task change` and make
conflicts take priority for every task. In JSON, check `schema` 1, `task`, `action`,
readable `advice` and the Git `state` (`outside`, `empty`, `clean`, `working`,
`staged`, `mixed` or `conflict`). Test that a suggestion never runs the command.
Check that `hooks` points to `ariki doctor --hooks`. For `impact`, compare tracked
edits against HEAD with `ariki graph impact` and committed changes against an
explicit `--base`. If any file is untracked, check `git status` and review the
change before suggesting impact analysis. With mixed changes, check status,
`git diff` and `git diff --cached`. For a clean resume, choose the base
independently and use it for both handoff and fresh CI.

## Testing local history

Run `cargo test --lib telemetry` and `cargo test --test e2e telemetry`.
Use disposable data directories for permission, migration and lock tests.
Keep the English and Spanish privacy guides in sync with the SQLite policy.
The hook decision must survive a storage failure.

Run `cargo test --test stats` for the [checkout filters](src/commands/stats.rs).
Exercise repeated `--checkout LABEL=PATH` with disposable Git roots and public
aliases. Check that the [comparison](src/telemetry/checkouts.rs) keeps paths,
session IDs and costs out of both formats. Distinguish a missing database from
zero matching events. Verify that reading a WAL database fails without creating
SQLite companion files. For `--git-phases`, test the inclusive start and exclusive
end against fractional timestamps. Verify that unexpected names and decisions
stay in fixed categories and that zero events never imply a successful push.

## Testing the Stop counter

With Kimün on PATH, run `cargo test --test e2e stop_`. Start with a dirty
file and exhaust the counter. Cover a return to the baseline, a restore to
HEAD and an independent commit. A skipped check must still let the next
violation block. Check the recorded decision as well as the client response.

## Testing hook registration drift
Run `cargo test --test e2e sync::` in a disposable test environment. Check all
four adapters, missing Git hooks and uncertain input. Compare files before and
after. A registration check cannot establish trust or execution.

## Testing setup recommendations
Use disposable Git repositories for `cargo test --lib setup::`. Compare generic
JSON and YAML with nested JavaScript providers and root workflow files. Include
a pin without mise and check that incomplete scopes still show known packages. Never run a real package installer for these fixtures.

## Testing CI details

Run the CI and handoff fixtures with and without `--health-details`.
Check that the default JSON remains compatible and a cached health step
does not claim fresh timings. Keep both assistant guides clear about which
rows are measured and which result controls signoff.

## Website updates
Read the [positioning and evidence](brand/README.md#what-the-home-page-promises) first.
Lead with why code needs to stay understandable and easy
to change after the first release. See [who Ariki serves](docs/architecture/vision.md)
and [the feedback loop](docs/WHY.md). Keep the first Git check in the
walkthrough. Review the headline, search preview and evidence link together
in both languages. Check that both home pages link to the same release
described in the English and Spanish changelogs. The 500th commit is an illustration, not a measured outcome.

Follow the [measurement checks](docs/LAUNCH.md#website-checks) in both languages.
Keep the release SVG and CSV at `#dogfood`. Link to the release table and from
there to the early commit archive. Load `history.js` only on the archive pages.

In both assistant guides, explain that a handoff match covers Git revisions only.
Keep the first section of both assistant guides focused on checking a change.
The next section links to every published documentation page in that language.
Keep both files within 4,608 bytes each. Give each task one entry and link to details. Keep test queues and graph impact under separate task headings.
When updating guard examples, state the limits of local branch detection in both references.
Use Ariki for the product and preserve lowercase executable names, paths and URLs.
Update both languages together, including the assistant guides when commands change.
Edit the English and Spanish Starlight trees under `site/src/content/docs/` and the
assistant guides under `site/public/`. Run `just site-check` (Bun, Node.js and Python 3.9+) before review. Confirm the automatic Cloudflare
beacon on a preview using the [website checks](docs/LAUNCH.md#website-checks).

## Testing guard diagnostics
Keep both assistant guides aligned with the guard reference. Check the rule code and the
one-based project rule number without printing the pattern. Test the four client responses
in src/adapters_test.rs and the CLI in tests/e2e.rs. Confirm Codex still denies an approval request.

Test malformed TOML and incorrect value types with synthetic patterns. Check both output streams for leaks. An empty `ariki guard` result is unknown. Test client hooks separately because configuration errors fall back to defaults.

## Testing local test queues
Use synthetic roots for queue and policy tests. See the [resource fixtures](src/resources/README.md).
Run `cargo test --lib resources::` and `cargo test --test resource_fifo --test resource_runner -- --test-threads=1`.
Verify both forms of the resource option and the required separator with `cargo test --lib guard::tests`.
Keep the two CLI references and both assistant guides aligned with `ariki run --help`.

## Testing worktree cleanup

Test a clean Git status with edits hidden by index flags, a partial file listing
with warnings and a known process directory with an unreadable process name.

Exercise late commits before and after folder removal, a branch selected during deletion,
recreation with and without a newer commit, an unavailable checkout directory,
and an ignored file whose apparent copy points back into the candidate. Only
run destructive cleanup tests inside disposable repositories.
`ariki wt clean` deletes folders, so every doubt keeps the worktree. Cover in `src/worktree/` a failed
process listing, a failed `git status` and a failed `git ls-files`. Test the look before removing by itself. Test ignored files, copies of the main checkout and a
process inside a subfolder. Read file names with `run_bytes` (`src/util.rs`), since one
that is not UTF-8 empties a text listing. Include such names, hidden untracked files, entries that cannot be read and a file
written between the first look and the removal (`src/worktree/clean.rs`). Add to `worktree.regenerable` only what a tool rebuilds, never local state
such as `.wrangler` or `.terraform`. Keep both worktree guides and both configuration references aligned.

## Testing installation and updates
- Exercise `[commit].agent_attribution` from `templates/ariki.toml` with disposable projects.
  Check Claude Code settings separately from the shared instruction. Preserve human credits,
  required disclosures and DCO sign-offs. Test reinstall, client defaults and preserve mode.
  In `tests/e2e.rs`, check that the credit instruction has its own heading outside the prohibitions.

Keep the guide examples in `site/public/llms.txt` and `site/public/es/llms.txt`
aligned with `ariki updates --help`, `ariki doctor --help` and `ariki statusline --help`.
When editing `src/project/suite.rs`, test the missing test command notice with code, with documentation only and with an unreadable configuration. In mixed projects, verify that a blank npm test script or the default placeholder still allows discovery of a real suite. Never print the configured command in doctor. Keep the notice aligned in both assistant guides.
Test status line snippets with isolated homes. Keep Codex on native fields.
Keep both assistant guides aligned on invalid handler shapes, ambiguous commands and the limits of inventory evidence.
Use `ariki doctor --hooks` to compare user and project settings with observed dispatches.
Keep doctor labels independent of profile text. Test discovery with synthetic mixed groups
and missing inventory. Only the client can supply trust evidence.
Verify the configured timeout comes from the selected local handler, even when a sibling has a different timeout. Never infer runtime failure from that setting.
Check mixed groups and project and user profiles separately. A matching inventory slot alone cannot verify command identity.
Exercise Git hook checks in disposable repositories. Never run suspect hooks during diagnosis.
Exercise Git command approvals with `cargo test --test e2e approvals_are_interactive`, which runs
`tests/command_approval.py` in a disposable repository and HOME with the built binary. The script refuses direct execution to protect your checkout.
Never approve commands on a user’s behalf. Test that the shell guard denies approval changes but allows diagnostics.
Cover approved Git LFS settings and rejection of checkout interpreters. Test directory links with trailing separators. Use inert fixture values for repository Git commands. Check startup pauses before the baseline and keeps the Stop quality retry budget intact.
Run the [Node observer tests](tests/codex-observer.mjs) against the local binary with `just test`. Verify that startup errors without process pipes do not signal an unstarted child. Assert that synchronous launch exceptions also hide private paths.
Test the optional Codex stream with reordered completions and interrupted input.
Run `node tests/codex-hook-feed.mjs | target/debug/ariki doctor --hooks --codex-stream-stdin` after `cargo build`.
Use synthetic notifications for `--codex-events-stdin`. Test ambiguous slots and mixed outcomes without logging commands or paths.
Test history with the project file absent. Never infer the launcher from a recorded call
or count an intentional policy block as a broken hook.
Exercise `--fix` only in disposable repositories with isolated profiles. Verify that
linked profiles are readable and repair leaves their targets untouched. Test setup in an isolated home with a simulated
package manager. The repository helper in `tests/e2e.rs` gives each fixture its own
HOME so session hooks cannot touch personal update settings. Never run real
package upgrades as part of the test suite.
When a Git gate changes, check in `tests/e2e.rs` that its telemetry row has a duration. A duration of 0 means not recorded, and `ariki stats` leaves it out of p50 and p95.

For progressive health, keep the grade target visible in both assistant guides.
Cover missing file measurements, deletions and Git-detected renames in both metrics.
Exercise a divergent target, unchanged debt, same-name functions, missing tools and a
regression smaller than the displayed score precision. Use synthetic repositories.
When isolating scanners, keep the runner Git on PATH for committed snapshots. The system Git may lack `--no-lazy-fetch`.
For CI changes, exercise a disposable checkout with and without the selected tools on PATH.
Check `ariki ci --strict --json` against the unmodified plan, a cached run and missing tools.
Test [health reporting](src/ci/health.rs) with two unavailable scanners and a failing gate.
Keep the primary result first. Check the tool names and extra task indices in [the fixture](src/ci/health_test.rs).
The cache key covers the effective config, `.kimun.toml` and installed scanners
(`src/ci/fingerprint.rs`, covered in `fingerprint_test.rs`). Keep `Config` formatting order
stable and add new scanners there. Out-of-tree input cases are in `tests/support/ci_inputs.rs`.
Compare push and CI with whitespace-only lint and test commands. The plan and JSON
must agree on skipped checks. Test blank entries in `ci.steps` separately, including
cache reuse and the failing step index in both text and JSON. Verify the CLI
explains how to fix the entry. Cover tracked shell scripts in the push notice.
Use a real Biome executable on PATH if the mise shim cannot find its version under the test HOME.

When changing the [caller command](src/commands/graph_cmd.rs), run the
[caller fixtures](tests/graph_callers.rs) with `cargo test --test graph_callers`.
Check the [graph report](src/graph/evidence.rs) against an empty
[selection](src/graph/evidence/selection.rs), a failed
[batch](src/graph/evidence/batch.rs) and malformed [matches](src/graph/hit.rs).
Check [graph exports](src/graph/mod.rs) and [scan results](src/graph/scan.rs)
when reviewing changes to the caller interface.
Keep the JSON aggregate free of names and paths. A completed search still
needs review when an external function shares a local name.

For impact analysis, test both legacy Kimün explanations and structured cause codes.
Unknown codes must preserve name matching. End-to-end tests require a working
`km --version` in CI. Only a missing local executable may skip dependent fixtures.

## Releasing behavior changes
Every user-visible behavior change needs a release. Update the changelog, both
READMEs and both languages of the site. Before tagging, follow the
[release checklist](docs/LAUNCH.md#release-checklist). A merge alone leaves
installed binaries and the public site unchanged. Group unreleased changes under
the version being tagged. Compare both assistant guides with the release notes.
Update the version in both READMEs and both `site/src/pages` home pages with `Cargo.toml`.
When release branches overlap, check the intended order before tagging. Preserve
each earlier release entry in both languages when resolving changelog conflicts.
Keep assistant guides version-free. Link to the localized changelog and revise task
advice when behavior changes. Put detailed instructions in the linked documentation.
When CI output changes, check examples against a strict JSON run with missing
scanners and use check names instead of positions in the steps array.

## Rules the code does not show
- Keep dependencies few and start-up fast: ariki runs inside every hook, on every machine.
- Unit tests live next to each module in `<name>_test.rs` (kimün's convention), wired with
  `#[cfg(test)] #[path = "..."] mod tests;`. End-to-end tests are in `tests/e2e.rs`.
- Defaults live only in `templates/ariki.toml` (linking to `/docs/reference/configuration/`); `config.rs` merges `.ariki.toml` over it.
- Hooks fail open on ariki's own errors and never trap an agent (stop budget in `stop.rs`).
- Everything sent back to a model goes through `util::cap`.
- Agent-specific JSON lives only in `adapters.rs` (input and answers) and `wiring.rs` (hook
  files). Policy (`hooks.rs`, `guard/`, `gates/`) must not know any CLI's dialect.
- A guard rule ships with tests of what it blocks and of what it must let through. Preserve raw command denials when joining shell continuations. Both assistant guides must state that guards depend on the client forwarding the command.
- Nothing leaves the machine: telemetry is local SQLite unless the user configures OTel.
- GitHub Actions are pinned to a commit SHA (kimün's infra gate fails otherwise).

## Quality gates (ariki + kimün)
- This repository enables `gate.stale_docs`. Include documentation that covers or links to
  changed code. Run `ariki check` before staging and `ariki check --stage` before committing.
  Exercise Stop, Git and CI in `tests/e2e.rs` when a gate changes. Use `just test` to isolate
  fixture repositories from personal Git configuration. Keep Git diagnostics enabled
  in the staged documentation and progressive command tests (`GIT_TRACE=1`).
  For progressive duplication compare raw Git objects at the unique merge base.
  Verify HEAD and the baseline on regular Git blobs without filters or links.
  Disable lazy fetching before [listing snapshot trees](src/gates/duplication/baseline/tree.rs), probing an empty tree,
  streaming blobs or diffing for duplicate blocks. Test with a missing subtree.
  Keep snapshot errors independent of the gate that requested the files.
  Exercise denominator growth, absolute line growth, incomplete reports, and
  a policy that stays strict after reaching its target. Never cache a pass for that comparison.
  With Ruby, Prism and RuboCop available, run `python3 tests/progressive_ruby.py target/debug/ariki` after a local build.
  Exercise same-line Ruby declarations and repeated owners. A fix in one declaration cannot offset a new violation in another.
  For progressive lint, compare the index with HEAD even on a partial stage.
  For handoff changes, run `cargo test --test e2e handoff`. Keep the trusted target independent of the report and test dirty worktrees and malformed input.
  Cover partial-stage notices on non-ASCII paths in `tests/e2e.rs`.
  In both assistant guides distinguish RuboCop on changed Ruby files from
  the full project lint command. Test a divergent base on push and in CI.
  Test both strict and progressive duplication with a distinct Git base when editing
  `src/gates/duplication.rs`. Calibrate inherited debt before initialization and
  test an independent Kimün limit separately. For overlap diagnostics, check the
  first added range inside the block in both push and CI. Keep project paths out
  of CI JSON. See [the regression tests](tests/support/duplication.rs) and
  [range intersection](src/gates/duplication/overlap.rs).
  Cover forced Git color and
  deletions on a diverged base in `src/gates/duplication_test.rs`. Preserve whitespace in NUL-delimited
  Git paths in `src/util.rs` and cover it in `src/util_test.rs`. Keep both assistant guides aligned
  with the configuration reference on Ariki’s ceiling, Kimün’s independent
  limit and the fixed duplication check in `templates/ci.yml`.
  For caller queries, test Git trace output alongside unreadable files. A diagnostic must never become a path.
  Run `cargo test --lib invalid_git_diagnostics` to verify that invalid UTF-8 in a Git error cannot hide a skipped file.
  Keep incomplete calls in the [scanner regression](tests/graph_callers.rs) when changing [row validation](src/graph/evidence/stream.rs).
  With Git diagnostics enabled, status and hash queries must read stdout alone and still check the exit code.
  The same holds for Kimün results: call it through `util::run_data`, since it warns on stderr in
  shallow clones. Exercise the old Git fixture with duplication and complexity
  enabled together. Keep `src/util/offline.rs` shared between blob reads and rename detection.
  A partial clone needs protection against lazy fetching. Cover true and false promisor flags.
- Never commit to main: `ariki wt new <name>`, work in that worktree, `ariki wt sync` often.
- Every edit is formatted for you (rustfmt; never format by hand), then checked: linters, and
  functions above cognitive complexity 15 are flagged.
- When you finish, the changes of your session are gated against HEAD; a commit gates only
  the stage; a push runs full kimün (score, duplication, infra, docs) and the tests.
- Never bypass hooks (`--no-verify`, `core.hooksPath`, `HUSKY=0`). Fix what they report.
- Ask tools for compact output: `km <cmd> --format short` (or `json` to parse).
- Commits follow Conventional Commits (`type(scope): summary`) and are signed off (`git commit -s`).

## Do not
- Read or print secrets (`.env`, keys, credentials).
- Rewrite shared history (`push --force` without lease, protected branches).
