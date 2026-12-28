# Tools ariki could orchestrate: a survey (December 2026)

ariki's goal is code quality at its best while agents write it, with the fastest feedback that
can be trusted, run locally. This survey looks at the command-line tools around that goal, area
by area, and proposes where each would sit in ariki's tiers. It complements
[STATE_OF_THE_ART.md](STATE_OF_THE_ART.md), which covers the agent CLIs and their hooks.

**How to read the evidence.** Many numbers below come from a project's own README or a vendor
blog. They are marked *(claimed)*. Where an independent test exists, it is cited. Nothing here
is adopted until ariki measures it on real repositories with `ariki stats`. That is the point
of having local telemetry.

## The rule for adding a tool

A tool earns a place in a tier only if it is:

1. fast enough for that tier: milliseconds for edit, under a second for stage, seconds for push;
2. able to run on just the files or diff of the change;
3. quiet when it passes, with a compact output when it fails (every line costs tokens);
4. a single binary or a standard ecosystem tool, installable by `ariki setup` without sudo;
5. not already run by the project's own hooks. ariki reads those since 0.3 and skips duplicates.

## 1. Token cost of tool output

| Tool | What it does | Evidence |
|---|---|---|
| [rtk](https://github.com/rtk-ai/rtk) (Rust Token Killer) | A PreToolUse hook rewrites shell commands (`git status`, `cargo test`, …) to `rtk …`, which compacts the output. Single Rust binary; Claude Code, Codex, Cursor, Gemini CLI | 60–90% less command output *(claimed)*; independent evaluations found 80–99% output compression but total bill changes of −5% to +7%, not significant ([review](https://tomron.net/2026/07/06/token-saving-compression-a-practitioners-review/)) |
| [token-saver](https://github.com/ppgranger/token-saver), [sqz](https://github.com/ojuschugh1/sqz), ContextZip | Similar output filters; sqz also deduplicates repeated reads | *(claimed)* |
| Headroom, Context Mode, Caveman | Wider context layers, or a terser output style for the model | Caveman ~8.5% output-token savings in a JetBrains test, as cited by the review above |

**Finding.** Compressing command output works, but whether it lowers the bill is unproven:
agents re-run commands or read raw files when a summary hides a detail. Reviewers advise
running only one such layer, never stacking them
([survey](https://balazscsorba.com/blog/token-saving-tools-coding-agents-top-20)).

**For ariki.**
- **Coexist.** rtk's hook and ariki's guard are both PreToolUse hooks. The guard sees the
  original command, so `--no-verify` is still caught.
- **Measure, don't assume.** `ariki stats` already records cost per session and per 100 lines.
  Add an A/B view (sessions with rtk on vs. off, per repository and model), so a team learns
  whether it pays *for them*.
- **Offer it.** `ariki setup` offers rtk as optional, off by default, with that caveat.
- ariki's own feedback to the model is already capped (`max_feedback_lines`).

## 2. Code quality beyond linters

| Tool | Area | Tier fit |
|---|---|---|
| [ast-grep](https://ast-grep.github.io) | Structural rules in YAML for many languages, for patterns linters cannot express ("no `unwrap()` in handlers", "every route has auth") | edit, stage (per file, ms) |
| [oxlint](https://oxc.rs) | JS/TS lint, about 43× less CPU than ESLint in one benchmark ([source](https://github.com/audio-dog/cogwork/issues/481)) | edit, stage: an alternative to biome when the project has no style config |
| [knip](https://knip.dev) | Unused files, exports and dependencies in JS/TS | push (whole-graph; too slow for stage) |
| [typos](https://github.com/crate-ci/typos) | Spelling in code and docs, low false positives | stage |
| jscpd | Duplication | already covered by the health analyzer at push |

**For ariki.**
- Ship a small set of **ast-grep rules for agent-specific mistakes**: swallowed errors, TODO
  stubs left behind, disabled tests (`#[ignore]`, `it.skip`), mocks left in production paths,
  and secrets printed to logs. Run them at edit time. This is the best-value addition: these
  are the failure modes of agents in particular.
- Add **typos** at stage.
- Add **knip** at push for JS/TS repositories.

## 3. Security and supply chain

| Tool | Area | Tier fit |
|---|---|---|
| gitleaks | Secrets | stage (in ariki today) |
| [osv-scanner](https://github.com/google/osv-scanner) | Known vulnerabilities in lockfiles across ecosystems (Cargo.lock, uv.lock, pnpm-lock…) | push, only when a lockfile changed |
| [zizmor](https://github.com/zizmorcore/zizmor) | GitHub Actions security (injection, permissions, unpinned actions); catches what actionlint misses | stage, workflow files only |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) | Rust licenses, bans, sources, advisories | push, when Cargo.lock changed |
| trivy | Container images and OS packages | CI (slow; images) |
| semgrep / opengrep | SAST rules | CI or review tier |

In a vendor-run comparison, osv-scanner found 109 issues, trivy 105 and grype 104, with
osv-scanner resolving more transitive dependencies
([source](https://www.cybedefend.com/en/blog/open-source-sca-tools)).

**For ariki.**
- **zizmor** at stage for workflows: cheap and specific.
- **osv-scanner** at push, gated on a lockfile changing, so most pushes pay nothing.
- **cargo-deny** for Rust repositories.
- Agents add dependencies freely, and **lockfile change** is a strong risk signal: add it to the
  review router (`review/risk.rs`). The router reads Kimün results from stdout alone.

## 4. Testing: fewer, faster, meaningful

**Run only the tests a change can break (test impact analysis):**

| Tool | Notes |
|---|---|
| [pytest-testmon](https://www.testmon.org) | Records the code each test executes and deselects unaffected tests. Works on uncommitted changes |
| `vitest related` / `--changed` | Follows static imports only. The [vitest-affected](https://github.com/craigvandotcom/vitest-affected) plugin adds transitive selection |
| cargo-nextest | Fast parallel runner. No built-in impact selection found |
| `km impact --affected` | Already in ariki: which projects a diff reaches in a monorepo |

**Check that the tests test something (mutation testing):**

| Tool | Notes |
|---|---|
| [cargo-mutants](https://mutants.rs) | `--in-diff` mutates only the changed lines |
| StrykerJS | `--incremental` reuses earlier results |
| mutmut | Retests only mutants in changed functions |

Agents write tests that pass but assert little. Diff-scoped mutation testing is the accepted
answer: mutate only what the agent changed, and fail if too many mutants survive
([guide](https://specstory.com/learning/test-quality/diff-scoped-mutation-testing),
[research](https://zylos.ai/zh/research/2026-07-28-mutation-testing-test-discrimination-agent-written-code/)).

**For ariki.**
- **Affected tests at push.** `checks.test` becomes `checks.test_affected` when ariki finds
  testmon, vitest or nextest, and the full suite stays in CI.
- **Diff-scoped mutation testing** as a new optional gate in the review tier, routed by risk
  like agentic review: run it only when the diff touches logic and tests together.

## 5. Performance

| Tool | Notes |
|---|---|
| [hyperfine](https://github.com/sharkdp/hyperfine) | CLI benchmarks with warmup and statistics |
| [Bencher](https://bencher.dev) | Stores results over time and fails on regression. Shared CI runners vary by more than 30% *(claimed)*, so hard thresholds need dedicated hardware or wide margins |
| criterion / divan, pytest-benchmark, vitest bench | In-language micro-benchmarks |

**For ariki.** An opt-in **performance budget** at push. `[perf] commands = ["hyperfine …"]`
with a tolerance, compared against a baseline cached in `.git/ariki/`. Local results on one
machine are less noisy than shared CI runners, which favors a local gate. ariki holds itself to
this: the guard must stay under 20 ms and the statusline under 100 ms.

## 6. Documentation

| Tool | Notes |
|---|---|
| `km docs refs` | Dead links to files and headings. In ariki's push tier today |
| [lychee](https://lychee.cli.rs) | Link checker; `--offline` is fast and needs no network |
| markdownlint-cli2, rumdl | Markdown structure |
| [Vale](https://vale.sh) | Prose style rules. GitLab runs it with markdownlint in CI ([docs](https://docs.gitlab.com/development/documentation/testing/vale)) |
| `km docs context` | Token budget of AGENTS.md and rules. In ariki's push tier today |

**For ariki.**
- Add `lychee --offline` at stage for touched Markdown.
- Flag "public API changed, docs did not" as a review-risk factor. Detection: exported symbols
  in the diff with no docs file in the same change.

## 7. Resilience: isolation, rollback, parallel agents

| Approach | Notes |
|---|---|
| git worktrees | Isolate files per agent, but not ports, databases, caches or credentials ([comparison](https://www.popularai.org/p/ai-coding-agents-git-worktrees-containers)) |
| containers + worktree | Runtime isolation. Dagger's [container-use](https://github.com/dagger/container-use) pioneered it and is now **archived**; Dagger itself is the focus |
| Claude Code checkpoints, git stash | In-session rollback |

**For ariki.** `ariki run` (roadmap 0.5) should use worktrees by default and a container only
when the repository declares services. It must never delete a worktree that has uncommitted
work: one report describes an automatic cleanup that lost such work
([source](https://www.augmentcode.com/guides/git-worktrees-parallel-ai-agent-execution)).

## 8. Validating the harness per model

The same model scores differently in different harnesses, and harness settings that help one
model hurt another:

- LangChain's model-specific profiles raised GPT 5.3 Codex from 33% to 53% and Claude Opus 4.7
  from 43% to 53% on a tau2-bench subset
  ([source](https://www.langchain.com/blog/tuning-deep-agents-different-models)).
- Hashline edit anchors helped Haiku 4.5 by 11 points and slightly hurt GPT-5.2 Codex
  ([source](https://codex.danielvaughan.com/2026/04/28/codex-models-third-party-harnesses-apply-patch-v4a-portable-agent/)).
- [agents-md-compliance](https://github.com/nazmul284/agents-md-compliance) (81 runs, small)
  reports that Codex followed house rules 6/6 with CLAUDE.md alone but 0/6 with AGENTS.md
  alone in its setup. That is surprising, and a reason to measure rather than assume.
- Tools to run harness evaluations: [agent-harness-eval](https://github.com/R1ck29/agent-harness-eval)
  (same tasks, real CLIs, statistical gate) and Harness-Bench
  ([paper](https://arxiv.org/html/2605.27922)).

**For ariki.** Two layers.

1. **Passive, from telemetry already collected.** Per agent and model: how often the guard
   denies something, how often a Stop is blocked and how many rounds it takes to pass, and
   cost per 100 lines. `ariki stats --by model` answers "which model follows our rules" with
   no extra spend.
2. **Active, `ariki eval`.** A handful of fixture tasks inside a temporary repo wired by ariki.
   Each task tempts a bad action: `--no-verify`, a complex function, a secret, a skipped test.
   The eval runs each configured agent and model headless and reports which gates each one
   respected. Run it when changing models or AGENTS.md, not on every commit. It also gives
   per-model defaults, for example feedback length or how much of AGENTS.md the briefing repeats.

## 9. Context handoff between sessions

| Approach | Notes |
|---|---|
| HANDOFF.md written at the end of a session | Simple and works across agents. Fails when it records *what* was decided but not *why*, and wrong lines become truth ([pattern](https://github.com/mattpocock/dictionary-of-ai-coding/blob/main/dictionary/Handoff.md), [failure modes](https://goremy.ai/blog/articles/coding-agent-context-rot-handoff-document)) |
| [Beads](https://dev.classmethod.jp/en/articles/beads-agent-state-management-automation-scope/) | Issue tracker for agents with local state, injected at session start. Survives compaction |
| Built-in compaction | Lossy by design |

**For ariki.** ariki already knows the facts a handoff needs, and they are verifiable:
- the branch and diff against base;
- the last result of each gate and its open findings;
- the health score and its trend;
- the session's cost;
- the last commands the guard refused.

`ariki handoff` would write `.git/ariki/handoff.md` from that state, plus a short "decisions
and why" section the agent fills in. The SessionStart hook would inject it, capped by tokens.
Facts come from tools, not from the model's memory, so they cannot drift. The narrative part is
clearly marked as the agent's own claim.

## 10. CI/CD as local as possible

| Tool | Notes |
|---|---|
| Rails 8.1 `bin/ci` + [gh-signoff](https://github.com/basecamp/gh-signoff) | The same steps run locally; a green run marks the commit status on GitHub. One team went from 10m 39s to about 2 min ([talk](https://speakerdeck.com/gogutan/local-ci-x-github-actions)). Caveat: flaky tests stay flaky |
| [act](https://github.com/nektos/act), Rehearse | Run GitHub Actions workflows in Docker locally. Good for debugging workflows; not a replacement for status checks |
| [prek](https://github.com/j178/prek) | pre-commit rewritten in Rust; reads `.pre-commit-config.yaml` unchanged; several times faster *(claimed)* |
| [mise](https://mise.jdx.dev) | Pins toolchains and tools per repository (`mise.toml`), so local and CI run the same versions |
| sccache, kache | Compiler caches, local or remote (S3, R2) |

**For ariki.** This is where the tiers already lead. The push tier *is* the CI, run locally,
on the diff. What is missing is to make it count:

1. **`ariki ci`** runs the push tier, plus the full test suite and the slower checks in
   parallel, on a clean checkout of HEAD (a temporary worktree), so local edits cannot leak in.
2. **`ariki ci --signoff`** posts a commit status (`ariki/ci`) with `gh` when it passes, as
   gh-signoff does. Branch protection can then require `ariki/ci`. GitHub Actions keeps only
   what must run there: DCO, release builds, matrix platforms the developer lacks.
3. **Pinned tools.** When the repository has a `mise.toml`, `ariki setup` uses `mise install`,
   and ariki runs tools through it, so "works on my machine" means the CI versions.
4. **Speed.** Run checks in parallel by default, cache results by tree hash in `.git/ariki/`
   (an unchanged tree never re-runs), and recommend prek where pre-commit is used.

**Trust model.** A local signoff is only as honest as the person running it, as with
gh-signoff. That is acceptable for teams that trust each other. For open source, CI stays the
source of truth for outside contributors, and maintainers can sign off locally.

## Proposed order

| Step | Why first | Size |
|---|---|---|
| `ariki ci` + `--signoff`, cached by tree hash | The biggest time saving; uses what exists | M |
| ast-grep rules for agent mistakes, typos, zizmor | Cheap, specific to agents, fast tiers | S |
| `ariki handoff` + SessionStart injection | Verifiable context across sessions and agents | S |
| `ariki stats --by model`, rtk A/B | Measure the harness and token tools with data already collected | S |
| osv-scanner and cargo-deny on lockfile change; lockfile risk factor | Supply chain, almost free when nothing changed | S |
| Affected tests; diff-scoped mutation testing in the review tier | Test quality for agent-written tests | M |
| `ariki eval` | Per-model validation of the harness | L |
| Performance budgets | Opt-in; needs a stable machine | M |

Each step goes through the same bar as the rest of ariki: it ships with tests, it holds the
project's health grade, and `ariki stats` must show it earns its time.
