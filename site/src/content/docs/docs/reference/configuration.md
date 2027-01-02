---
title: Configuration
description: Configure Ariki thresholds, linters, SAST scanners, guard rules, and review agents in .ariki.toml.
---

`.ariki.toml` holds only what you override; every key and default lives in [`templates/ariki.toml`](https://github.com/ariki-tools/ariki/blob/main/templates/ariki.toml). Unknown keys fail fast so a typo never silently disables a gate.

## Example `.ariki.toml`

```toml
[gate]
fail_below = "A-"            # minimum project grade on push
cognitive_max = 12           # stricter than the default 15
stale_docs = true            # flag code changes without linked doc updates
push_scope = "changed"       # or "project" to compare whole-project score

[commit]
agent_attribution = "omit"
signoff = true               # require Developer Certificate of Origin (git commit -s)

[checks]
lint = "cargo clippy --all-targets -- -D warnings"
test = "cargo test --quiet"
# required_sast = "opengrep" # or "semgrep" with committed rules file at repo root

[guard]
extra_deny = ["terraform\\s+destroy", "kubectl\\s+delete\\s+ns"]

[review]
agents = ["claude", "codex"]
models.codex = { deep = "gpt-6" }
```

## Setting the test command

Set `test` under `[checks]` to the command that runs your tests before a push and in `ariki ci`. If it is empty and the repository has code, the push gate reports `no tests ran` and `ariki doctor` shows a warning. Both suggest a command when they detect one. Review it before you set it, because Ariki will run it.

A command made up of whitespace counts as empty. In `ariki ci --json`, look for `lint` or `test` in `skipped` with reason `not_configured`. The missing test notice also covers tracked `.sh` and `.bash` scripts. A blank item explicitly listed in `[ci] steps` fails the run, even if an earlier version cached a pass. For example, `ci.steps[0]` identifies the first item. Supply its command or remove that entry.

The notice does not fail the push. It covers only this setting. Tests that run in hosted CI or another hook manager do not count.

## Requiring a SAST scanner

Set `required_sast = "opengrep"` or `required_sast = "semgrep"` under `[checks]` and commit `.opengrep.yml` or `.semgrep.yml` at the repository root. With a required scanner configured, `ariki push-check`, the pre-push hook, and `ariki ci` scan from a clean checkout and block on missing tools, missing rules, errors, or findings.

## Progressive lint for Ruby

Set `progressive_lint = ["rubocop"]` under `[gate]` to improve Ruby code without fixing every existing finding in the file. Ariki blocks new violations and worsening metrics. The default is `[]`.

For example, reducing a method's complexity from 15 to 12 with a limit of 10 counts as progress. Increasing it to 16 or adding a second method with complexity 12 still fails. Removing one violation cannot offset a different one.

Install RuboCop and Ruby with Prism only when enabling this check. Matching includes the enclosing module, class and method. An identical violation in another method counts as new. An excluded file or unverifiable origin stops the comparison. Repeated declarations use source order. Dynamic blocks within a method may share an identity. With linters enabled, Ariki checks changed `.rb` files under the same current rules. Edit and stop checks compare the working file with HEAD. `ariki check --stage` compares the Git index with HEAD. Push and `ariki ci` compare HEAD with the common ancestor of HEAD and the supplied base. Project lint commands still run in full.

Each inherited finding can match once. The path, rule, severity, column, source line text and message must match. Ariki recognizes lower numeric metrics, shorter parameter lists on a unique method header and shifted line references in alignment and duplicate method findings. New and renamed files start without a baseline. Syntax errors, missing RuboCop and invalid reports fail the check.

Ariki runs up to four RuboCop processes at once. The time budget is 40 seconds at edit time, 120 seconds at stop and commit and 600 seconds for push and CI. An incomplete check fails.

## Progressive project health

If your project has a C and the target is B, you can accept an improvement from 72 to 74 while keeping B as the goal. A drop to 71 blocks the change. Enable only the comparisons you need.

```toml
[gate]
fail_below = "B"
progressive_score = true
cognitive_max = 15
progressive_complexity = true
progressive_maintainability_min = 65
```

For progressive duplication, complexity and maintainability, a partial clone needs Git 2.45 or newer. With older Git, use a full clone. Ariki compares committed files without fetching missing blobs.

- **Project grade.** A base meeting the floor must stay at or above it. Below target, neither the grade nor the unrounded score may drop. Kimün trend checks and independent project limits still apply.
- **Cognitive complexity.** Functions match by path and name. An existing function above the limit can hold or improve. If the list of values for same-name functions changes while any still exceeds the limit, the check blocks for review.
- **Maintainability.** The optional minimum (0 to 100) applies to each file’s Kimün maintainability index (`km miv`). A file below the floor can hold or improve. New paths, including renames, inherit no allowance.

Complexity and maintainability each require a fresh result for every previously measured file still present, including destinations of Git-detected renames. Deleted files need no result. Renames must meet the full target. If a result disappears, check exclusions, file types and empty files. Git uses 50% similarity and limits exhaustive rename detection to 1,000 candidates. Large rewrites may appear as a deletion and an addition. Review exclusions for new paths separately. The project score alone detects only total loss of measurable code.

All three checks are optional, independent of duplication and off by default. Push and CI require a clean checkout. Run `ariki ci --strict --base origin/main`, replacing `origin/main` with your actual target branch. Ariki needs Kimün and a unique merge base. It does not reuse CI results. HEAD cannot serve as its own debt allowance. Complexity and maintainability use tracked files from both commits. Upgrade clients to 0.12.0 or later before enabling these options.

When both revisions have no code, Ariki shows a note. If only the new revision loses all measurable code, the score check blocks for review. Check exclusions before retrying. The first measurable code must meet the target. Text CI summaries include scores and targets. CI JSON keeps its existing diagnostic-free format. When Git selects HEAD as the base for a tag push or a branch deletion, the full targets apply even if the push adds no code.

## Progressive duplication

Set `progressive_duplication = true` in `[gate]` to prevent inherited duplication from growing and block added lines in duplicate blocks on push and in `ariki ci`.

If the block spans lines 40–52 and you added lines 38–42 and 49–50, Ariki highlights 40–42 first. Run `km dups --show-all --format json` in the same checkout and review every location in the group. The overlap tells you where your change touches the block. The duplication may predate your change. The gate still blocks it.

Kimün applies each revision’s tracked `.gitignore` rules to its snapshot. Ariki creates an empty `.git` directory for that purpose. It copies no hooks or local Git settings. Review changes to ignore rules separately because they can change which files count.

Use the actual merge request target. For a stacked branch run `ariki ci --fresh --base origin/parent`. Fetch enough history to find one merge base. Progressive checks measure both revisions afresh. Retain the CI summary lines to track the trend. More duplicated lines fail even when the percentage falls. Added lines inside duplicate blocks still fail if another copy disappears.

Use a full clone and Kimün with line counts (tested with 0.54.0). On clean checkouts Ariki compares regular Git files from both revisions in temporary directories and checks the counts against the working tree. Dirty pushes still include local files. Allow space for that tree. The comparison skips symbolic links and submodules. Review changes to exclusions, generated files and Kimün settings separately. Security checks keep the requested reference. The CI template retains its independent fixed gate.

The default ceiling remains 5%. Above the `[gate]` `max_dup_ratio`, the percentage must hold steady or fall against a base distinct from HEAD. Even below the ceiling, Ariki blocks added lines that overlap duplicate blocks, including edits within existing blocks and renamed files. Ariki identifies added lines from the common ancestor of HEAD and the base, including local worktree changes on push. Use `ariki ci --base origin/main` with a trusted, available base. Upgrade all clients before enabling this option. An incomplete measurement blocks the operation.

With this option on, duplication limits in `.kimun.toml` apply too, including its `[dups]` `max_dup_ratio`. With it off, the push passes `--max-dup-ratio` from `.ariki.toml`, which overrides that percentage. `ariki init` can create `.kimun.toml` through `km init`, so check the limit there before enabling the option. If Kimün rejects a measurement, run `km dups --show-all --format json` to see why. For example, a steady 8% can pass Ariki’s progressive check and still exceed an independent 2% Kimün limit.

The GitHub workflow written by `ariki init --ci` does not read this option. It runs `km dups --max-dup-ratio 5.0`, fails on debt above 5% and does not block added lines. Change that step before enabling the option.

## Cleaning worktrees

`worktree.regenerable` lists the file and folder names that `ariki wt clean` may delete with a landed worktree, because a tool rebuilds them. Your list replaces the default one. Use `worktree.also_regenerable` to add names, or paths from the root such as `"api/bin"`. Any other ignored file found nowhere else keeps the worktree. See [what clean keeps](/docs/guides/worktrees/#what-clean-keeps). Ariki before 0.29.0 rejects both keys, so update every installation before committing them.

## Agent attribution

By default, `ariki init` asks agents to omit automatic AI credits from commits and PR or MR descriptions. Human credits and sign-offs stay intact.

Set `agent_attribution` under `[commit]` in `.ariki.toml`. Rerun `ariki init` with the same agents and review the diff. Use `--no-git-hooks` if another tool manages your Git hooks.

- `"omit"` is the default. For Claude Code, Ariki fills missing `attribution.commit` and `attribution.pr` fields with empty strings in `.claude/settings.json`. It also sets a missing `attribution.sessionUrl` to `false` to omit the session link. Project settings take precedence over personal defaults. Ariki keeps custom project text and leaves attribution alone when the legacy `includeCoAuthoredBy` key is present. For Codex, Cursor or Antigravity it adds a marked instruction to `AGENTS.md`. Other agents reading that file see it too. Ariki skips linked `AGENTS.md` files and reports the skip without modifying the link or its target. If only `CLAUDE.md` exists, Ariki waits for you to create the shared guide. Edited or moved attribution sections are left for review.
- `"preserve"` leaves attribution settings as they are. Choose this before installing to manage credits yourself.
- `"client"` removes the exact Ariki instruction and empty Claude Code fields and a false `attribution.sessionUrl`, including manually set values. The client's other settings determine what it adds.

An instruction cannot prevent a client or organization policy from inserting credits. Ariki leaves personal profiles, existing messages and Git history alone. Upgrade all readers to 0.16.0 before committing the key.
