<p align="center"><img src="https://ariki.tools/assets/logo.svg" width="112" alt="Ariki logo: a moai with a red pukao"></p>

# Ariki

**Keep your code getting better as your project grows.** AI makes it easy to ship v1;
Ariki keeps quality rising at commit 500 by running local code checks in your Git
project. Use the terminal on your own or connect Claude Code, Codex, Cursor or
Antigravity. You decide what the software should do and how to test it.

[Start with a small edit](https://ariki.tools/docs/) · [See a real example](https://ariki.tools/#dogfood)

Website: [ariki.tools](https://ariki.tools) · [Leer en español](LEEME.md).

```
Opus 5.5/high · ctx 38% · $2.41 · cache 93% · 5h 41% · 7d 12%
⎇ feat/billing ±4 · health A 91.7 · change ✗2 · stage ✓ · push ✓
```

## Your first change

Run `ariki guide` in your project folder. It looks at Git and suggests one next step.
You can use it before setup, without an AI account. It runs no project tests and installs
nothing. In a project you trust, try `ariki check` after an edit. Fix one problem, run the
same check again and add a test that would catch the problem next time.

Returning to a branch? Run `ariki guide --task resume`. Resolve conflicts first,
then check pending changes. On a clean branch, identify the target revision
before checking any report. If the target is `origin/main` and you have a CI
report, run `ariki handoff --base origin/main < report.json`. A match covers Git
revisions only. If you need fresh evidence or have no report, run
`ariki ci --fresh --base origin/main` in a trusted project. Use the same
independently chosen target for both commands.

Teams can [require shared checks](docs/policy.md) with `ariki policy` or `ariki ci --policy`. Individual projects can skip this setup.

## Feedback in tiers: narrowest and fastest first

| Tier | When | What runs | Typical time |
|---|---|---|---|
| 0 · edit | the agent writes a file | formats it with the project's formatter (no tokens) · linters for that file · functions above cognitive complexity 15 · rules for agent mistakes on the lines it added | ~25 ms + linter |
| 1 · change | the agent says it is done (Stop hook) | what this session changed, vs HEAD (concurrent edits may overlap): linters, secrets, code health per file and per function · once, the calls it left behind (code graph) | < 1 s |
| 1 · stage | `git commit` | **only the stage**, exactly what the commit will hold, vs HEAD | < 1 s |
| 2 · push | `git push` | the whole project vs the base of the push: health trend and floor, duplication, infra security smells, dead doc links, agent-context budget, impact · your lint and tests | seconds |
| 3 · review | push, when the risk calls for it | agentic review: none, one fast model, or a panel of vendors in parallel | 0 – minutes |
| 4 · CI | `ariki ci`, on your machine | tiers 2 and tests in parallel on HEAD, cached by tree; `--signoff` marks the commit on GitHub | seconds |

The stage check compares the files selected for your next commit with HEAD.
New files must meet the project score within `commit_tolerance`. Existing files
can fail if they regress beyond that tolerance and end below the project score.
Functions also have a complexity limit. Some linters read the working file,
so review both `git diff` and `git diff --cached` when staging only part of a file.

Agent hooks can send findings back for another attempt. After repeated blocked
stops, the session can end with issues outstanding. Keep independent CI checks.

## Worktrees, never main

Every change happens in its own branch and worktree, from the freshest base; `main` moves only
when work is merged, and a commit on a protected branch fails.

```bash
ariki wt new feat/cart    # fetch, fast-forward main, new branch in ../repo.worktrees/feat-cart
ariki wt new f1 --from f0 # stacked: sync keeps f1 up to date with f0 (parents first with --all)
ariki wt sync             # fetch, fast-forward main, rebase (unpushed) or merge (pushed) this branch
ariki wt clean            # remove worktrees whose work is in main: merged, rebased or squashed
```

At session start ariki fast-forwards the base in the background and tells the agent when its
branch is behind; the status line shows `↓N`. Stacked branches follow their parent (from
`--from`, the upstream, or the pull request's base) and `worktree.update = "merge"` never rewrites
pushed history. `clean` never removes a worktree with uncommitted
changes, a commit the base lacks, no commit yet, a process working in it,
or ignored files found nowhere else.

## Local CI and tasks with just

`ariki ci` (or `just ci`) is the CI on your machine: the health gates against the base, the
secrets of the commits being shipped, `just lint`, `just test` and any `[ci] steps`, in parallel,
on HEAD. Results can be reused while the tree, base, settings and scanners stay the same. Use `ariki ci --fresh` to repeat the checks. `ariki ci --signoff` sets the `ariki/ci` commit
status on GitHub with `gh`, so branch protection can require it and hosted CI keeps only what
must run there (in the spirit of Rails 8.1's `bin/ci` and basecamp's gh-signoff).

Run `ariki ci --strict --json` in a clean, trusted checkout. If Kimün is missing
or secret scanning is enabled and Gitleaks is missing, the step is `unavailable`.
With no other failures the report is `incomplete`. Local CI keeps exit code 0 in
that case. With `--strict` it exits 1 and `--signoff` always refuses incomplete
reports. A successful project task attests only to its exit code.

Each project says what its tasks mean in a `justfile`: `just test` is `bin/rails test` in Rails,
`cargo test` in Rust, `npm run test` in Node. `ariki init` writes one for the ecosystem it finds
(an existing one is only read), ariki's checks call `just lint` and `just test`, and the session
briefing lists the recipes so agents use them instead of guessing.

## The name

*Ariki* is the Rapa Nui word for **chief**: the hereditary leaders of Rapa Nui (Easter Island),
whose first *ariki mau*, supreme chief, was Hotu Matu'a in the island's tradition. The word is
shared across Polynesia: *ariki* in Māori, *aliʻi* in Hawaiian, *ariʻi* in Tahitian. A chief does
not do every task; it keeps the whole crew working well. That is ariki's job with coding agents:
it does not write the code or replace your tools, it makes every agent and every tool meet the
same bar.

The mark is a **moai**, the stone face of an ancestor who watches over the community, standing on
an **ahu**, the stone platform, and wearing a red **pukao**, the topknot of chiefs, carved from the
red scoria of Puna Pau. On the website the stones of the ahu are ariki's tiers of feedback: edit,
stage, push, review, CI. These are the heritage of the Rapa Nui people; we use them with respect
(see [brand/README.md](brand/README.md)).

## Guardrails

Before any shell command the agent runs (about 15 ms), ariki checks it:

- **denied**: `--no-verify`, `git commit -n`, redirecting or disabling hooks (`core.hooksPath`,
  `HUSKY=0`), force push without lease, rewriting `main`, `curl … | sh`, `rm -rf` of `/`, `~`, `.`,
  `.git`, `*`;
- **asks a human**: `reset --hard`, `clean -f`, `stash drop`, `sudo`, reading `.env`, SSH keys or
  cloud credentials (their contents would enter the model's context);
- your own rules: `extra_deny = ["terraform\\s+destroy"]`.

Test a command: `ariki guard "git push --force origin main"`. For sandboxing and malware-style
threats, add a security layer such as [Sage](https://www.helpnetsecurity.com/2026/03/09/open-source-tool-sage-security-layer-ai-agents/):
ariki guards the quality process; it does not replace a sandbox.

## Agentic review, routed by risk

`ariki review` (and the pre-push hook, with `review.mode = "auto"`) scores the diff: size, spread,
sensitive paths (auth, crypto, migrations, CI, infra, payments), changed lockfiles, callers without tests
(`km impact`), calls the change left behind (`ariki graph impact`), and the drop in code-health
score. Then:

- risk < 25: static gates only, no tokens spent;
- risk < 60: one agent, fast model (`claude` with `haiku` by default);
- risk ≥ 60: every configured agent (`claude`, `codex`, `agy`, `cursor`), deep model, in parallel.

Each CLI runs headless and read-only with the same prompt; answers are saved under
`.git/ariki/reviews/`. A finding at `block_on` severity (default `critical`) blocks the push.

## Observability

Every hook, gate and review is logged to a local SQLite database (`~/.local/share/ariki/ariki.db`),
and the status line records what each Claude Code session costs. Protect local logs, which can contain flagged commands. External reviewers and project tools may send data to other services.

Example output (illustrative numbers):

```
$ ariki stats --days 7
Hooks and gates
  agent:event                        runs  blocked  p50 ms  p95 ms
  claude:pre-tool                     812       14      15      22
  claude:stop                          96       21     240    1900
  git:pre-commit                       64        5     310     890
What fired most (rule → times)
  stop.gate                               21
  guard.no-verify                          9
Spend (from the status line)
  agent    model                  repo                 n      USD $/100 lines
  claude   claude-opus-5-5        api                 11    38.20        1.92
```

`ariki stats --json` for your own analysis, or query the database with `sqlite3`. `ariki otel`
prints the settings to send Claude Code's and Codex's own OpenTelemetry to any OTLP backend.

## Install

ariki is a single binary. It needs git 2.54+ and kimün 0.53+; the rest is optional (see [Tools](#tools)).

```bash
brew install ariki-tools/tap/ariki     # brings git and kimün too
cd your-repo
ariki setup                            # preview the tools for this repository
git switch -c chore/ariki
ariki init                             # register Git hooks and detected clients
git status --short                     # review the generated files
ariki doctor                           # what is installed, what is wired
ariki doctor --hooks                   # review Git hooks, diagnose agent hooks
ariki statusline --install             # optional: the status line in ~/.claude/settings.json
ariki statusline --config cursor       # also claude, agy, codex
```

`ariki doctor --hooks` reads Git hook configuration and hook files without running them. Ariki repeats this static check at agent session start and, when the Stop gate is enabled, before it. A warning (or a review that cannot complete) pauses startup tasks, including scheduled updates. At Stop it blocks the session up to three times in a row, then lets it end. `ariki init` stops with an error before writing anything until the warning is resolved; `ariki init --no-git-hooks` skips the review. Review the hooks in isolation and start a new session after resolving the warning. This cannot prevent Git or another tool from running hooks independently.

If a hook seems silent, check its registration and recent calls separately. A policy block can mean the guard worked. For Codex, you can also [compare a current inventory](https://ariki.tools/docs/troubleshooting/#compare-a-codex-inventory) with local hook definitions.

Without Homebrew: `curl -fsSLO https://ariki.tools/install.sh && sh install.sh` downloads the
binary for your machine and refuses it if its checksum does not match. From source:
`cargo install --git https://github.com/ariki-tools/ariki`.

`ariki init` is idempotent and never clobbers (see [Your existing setup](#your-existing-setup)).
It stops with an error while the Git hook review has warnings. It writes, when missing:

| File | Commit it? | What |
|---|---|---|
| `.ariki.toml` | yes | thresholds and switches, all optional ([defaults](templates/ariki.toml)) |
| `.git/config` (local) | no | named git hooks `ariki-stage`, `ariki-commit-msg`, `ariki-push`, and `ariki-index` (after a commit, the precise indexes in the background), written there directly |
| `justfile` | yes | the project's tasks for its ecosystem (an existing one is only read) |
| `.kimun.toml` | yes | the code-health analyzer calibrated to your code (`km init`) |
| `.claude/settings.json` | yes | SessionStart, PreToolUse(Bash), PostToolUse(Edit/Write), Stop |
| `.codex/hooks.json` | yes | same events; review new or changed hooks in Codex with `/hooks` |
| `.agents/hooks.json` | yes | Antigravity CLI, including a SessionStart baseline |
| `.cursor/hooks.json` | yes | sessionStart, beforeShellExecution, afterFileEdit, stop |
| `AGENTS.md`, `CLAUDE.md` | yes | Ariki adds one AI credit instruction to `AGENTS.md` for Codex, Cursor and Antigravity. For Claude Code it uses `.claude/settings.json`. |
| `.github/workflows/ariki.yml` | yes | with `--ci`: tier 2 on every pull request |

Each contributor runs `ariki init` once: the git hooks live in their own `.git/config`, never in
a versioned file. A versioned config pulled in with `include.path` would let any branch set
`core.fsmonitor` or a new hook and run code on the next `git status`; `ariki doctor` warns about
any such include, and `ariki init` removes the one versions before 0.3 used.
Without ariki installed, the hooks print a note and let the commit through; CI still checks.

Updates are optional. Use `ariki updates daily` to upgrade Ariki and Kimün at session start at most once every 24 hours, `ariki updates session` for every start or `ariki updates off` to opt out. If the project already manages Git hooks, try `ariki init --no-git-hooks`. [Homebrew options](https://ariki.tools/docs/getting-started/install/).

## Tools

ariki decides when each tool runs, on what, and what the agent hears back. Only installed tools
run; a missing optional one is skipped with a note. `ariki doctor` shows what you have.

| Tool | Used for | Tiers | `ariki setup` |
|---|---|---|---|
| [git](https://git-scm.com) 2.54+ | named hooks, next to any other hook manager (older git: classic hook files, only in Git's default hooks directory) | stage, push | required |
| [kimün](https://kimun.tools) 0.53+ | code-health score per file and project, cognitive complexity, duplication, infra smells, dead doc links, agent context budget, impact | edit, stage, push, review | required |
| [gitleaks](https://github.com/gitleaks/gitleaks) | secrets in the stage and in agent changes | change, stage | recommended |
| [ast-grep](https://ast-grep.github.io) | mistakes agents make and linters miss: focused or skipped tests, swallowed errors, debugger calls, stubs left behind; only on added lines; plus your `sgconfig.yml` · the code graph: callers of what a change removes or re-signs | edit, change, stage, review | recommended |
| [shfmt](https://github.com/mvdan/sh) | shell format, when the project chose it (shfmt keys in `.editorconfig`, or pinned in mise): formats edited scripts, checked at commit | edit, stage | from your project |
| [ruff](https://docs.astral.sh/ruff/) | Python lint and format | edit, stage | if Python |
| [biome](https://biomejs.dev) | JS, TS, JSON, CSS, unless the project uses eslint or prettier | edit, stage | if JS/TS |
| [shellcheck](https://www.shellcheck.net) · [rubocop](https://rubocop.org) · [hadolint](https://github.com/hadolint/hadolint) · [actionlint](https://github.com/rhysd/actionlint) | shell · Ruby · Dockerfiles · GitHub workflows | edit, stage | if present |
| rustfmt · gofmt · dart format | Rust, Go, Dart format | edit, stage | come with the toolchain |
| eslint · prettier · black | your own style, when the project configures it | edit, stage | from your project |
| [golangci-lint](https://golangci-lint.run) · [squawk](https://squawkhq.com) · [zizmor](https://docs.zizmor.sh) · [typos](https://github.com/crate-ci/typos) · [buf](https://buf.build) | stack profiles: Go packages, Postgres migrations, workflow security, spelling, Protobuf (`buf lint`, on the lines a change adds); only when the project chose them (their config file, or pinned in mise, then run through `mise x`), from the nearest directory with their config | edit, stage | from your project |
| [opengrep](https://opengrep.dev) · [trivy](https://trivy.dev) | security at push, on what the push changes, when the project chose them: opengrep with your own rules (`.opengrep.yml` or `.semgrep.yml`; only new findings, semgrep if opengrep is absent), trivy for Dockerfiles, IaC and lockfiles (`trivy.yaml`, `.trivyignore` or pinned; high and critical; the compromised 0.69.4–0.69.6 releases are refused). Pin both with mise | push, ci | from your project |
| [osv-scanner](https://google.github.io/osv-scanner/) · [cargo-deny](https://embarkstudios.github.io/cargo-deny/) | dependencies at push, when the push changes a lockfile and the project chose them: osv-scanner (`osv-scanner.toml` or pinned) reports the known vulnerabilities the push adds, against the base lockfile; it asks osv.dev about the packages, as it does in your CI. cargo-deny (`deny.toml`) checks advisories, bans, licenses and sources when `Cargo.lock`, a `Cargo.toml` or `deny.toml` changes, in each workspace the push touches; it judges the whole workspace, so a new advisory on an untouched crate fails too | push, ci | from your project |
| your lint and test commands | `checks.lint`, `checks.test`, detected by `ariki init` | push | yours |
| [just](https://just.systems) | the project's tasks: ariki calls `just lint`, `just test` | push, ci | recommended |
| [gh](https://cli.github.com) | `ariki ci --signoff` only | ci | yours |
| claude · codex · agy · cursor-agent | the agents ariki wires, and reviewers of risky diffs | all, review | yours |

## Your existing setup

`ariki init` reads what the repository already has, writes only what is missing, and says what it kept.

- **Hook managers** (husky, lefthook, pre-commit, simple-git-hooks, lint-staged) keep running; ariki's
  are named hooks beside them. At commit, ariki reads their config and skips the linters (and
  gitleaks) they already run; while the agent edits, it still runs them all.
- **Style**: an eslint or prettier config makes ariki run them from `node_modules/.bin` instead of
  biome; `[tool.black]` without ruff config means black instead of `ruff format`. Every linter
  reads the project's own config.
- **Commands**: `checks.lint` becomes your `npm run lint`, `make lint` or `just lint`, else the
  ecosystem's usual (`cargo clippy`, `go vet`); `checks.test` is your test script.
  If it is empty and the repository has code, the push and `ariki doctor` say that no tests run.
  Local CI lists blank lint and test commands as `not_configured`. An explicit blank entry in `ci.steps` fails and identifies its position. Push and doctor also warn about missing tests for tracked `.sh` and `.bash` scripts.
- **Agent settings**. `ariki init` appends missing commands, preserves hook order, matchers and timeouts, and names events to review with `ariki doctor --hooks`. Installation stops on invalid JSON, a symlink at the hook settings file or its parent directory, or an ambiguous launcher. Ariki leaves invalid JSON untouched without making a backup. An Ariki handler with the wrong nesting or a missing required type also stops installation.
- **Files** you have (`.ariki.toml`, `.kimun.toml`, `CLAUDE.md`, CI) are kept. Ariki adds one AI credit instruction to `AGENTS.md` for Codex, Cursor and Antigravity. For Claude Code it uses `.claude/settings.json`.
- **Status line**: `ariki statusline --install` keeps yours on top and adds ariki's lines below;
  `--replace` keeps only ariki's.

## Configuration

### Keep instructions close to the change

Enable `stale_docs = true` under `[gate]` to ask for a documentation update alongside
a code change. Ariki uses this setting in its own repository. Other projects start
with the check off. Upgrade the binary before adding this key.

For example, put this at the top of a Markdown guide in a repository that has a
calculator module.

```yaml
---
covers:
  - src/calculator.rs
---
```

Edit the module and run `ariki check`. Review the named guide, update its example,
stage both files and run `ariki check --stage`. Kimün also recognizes Markdown links
and some path references. Historical correlations alone do not block a change.
Use `km docs stale` to inspect older debt separately.

Stop filters findings to files in the session. The commit check uses the staged
diff and requires tracked Markdown and kimün configuration to have no unstaged
edits because patch analysis reads documents from disk. A new local kimün
configuration must be staged first. Push and local CI compare committed HEAD
with the base. Run these checks from the branch you intend to push. The gate
requires kimün with documentation impact support and a UTF-8 patch. It starts
after the first commit. Missing reports block the check. A document changed
anywhere in the range counts as updated, so reviewers must still verify the text.


### Gitleaks and required SAST

When installed and enabled, Gitleaks checks the commit range even on a CI cache hit. A nonzero exit from an invoked scan blocks the check. An absent optional scanner still needs a separate installation check in managed environments.

To require a specific scanner, add `required_sast = "semgrep"` or `required_sast = "opengrep"`
under `[checks]`. Commit the matching rules file at the root (`.semgrep.yml` or
`.opengrep.yml`). Leave this option unset for automatic detection and incremental scanning.

With a required scanner, `ariki push-check`, the ariki pre-push hook and `ariki ci` scan
the project from a clean checkout, subject to the scanner's exclusions. Push the checked-out
commit. Missing rules, missing tools, errors and findings block the check. CI runs fresh
and completes the health checks before project commands. For centrally enforced rules,
verify the tool and policy from a trusted CI configuration independent of the branch.

### Local SQLite privacy

New agent and Git events omit raw shell commands and Git failure messages from SQLite.
Existing rows are unchanged. Repository paths, session IDs and rule identifiers remain local.

### Example `.ariki.toml`

Set only the keys you want to change in `.ariki.toml`. Ariki reads the remaining
values from the [defaults](templates/ariki.toml) and rejects unknown keys.
See the [configuration guide](https://ariki.tools/docs/reference/configuration/) for a worked example.

```toml
[gate]
fail_below = "B"        # minimum project grade on push
cognitive_max = 15      # per function, on every edit and in the stage

[commit]
signoff = true          # require the Developer Certificate of Origin

[checks]
test = "cargo test --quiet"   # detected by `ariki init`; runs before push

[review]
agents = ["claude", "codex"]
models.codex = { deep = "gpt-6" }
```

## How it works

```
agent CLI ──stdin JSON──▶ ariki hook <agent> <event> ──▶ adapters: Event
                                                        policy: guard · checks · gates
                         ◀──the CLI's own answer JSON── adapters: answer
                                                        └─▶ SQLite (decision, rule, latency)
git ──named hook (.git/config)──▶ ariki git <event> ──▶ gates ──▶ review (by risk)
```

| Module | Role |
|---|---|
| `adapters` | what each CLI sends and expects (Claude Code, Codex, agy, Cursor) |
| `hooks` | the policy per event; never knows a CLI's dialect |
| `guard/` | rules for shell commands: `git` (hooks, history) and `shell` (catastrophes, secrets) |
| `checks/` | `lint` by language, `kimun` facts (code health), `snapshot` gate on the stage or working tree |
| `gates/` | tier 1 (change, stage), `commit` messages, `push` (tier 2) |
| `review/` | `risk` score and routing, the `panel` of headless agents |
| `statusline/`, `telemetry/` | the status line; local SQLite events and `ariki stats` |
| `install/`, `wiring` | `init`, named git hooks, the static Git hook review (`install/hook_review`), scaffolding, `doctor`; agent hook files |
| `project`, `setup` | what the repository already has; the tools this machine needs |

Adding a CLI means a parser and its answers in `adapters.rs` plus an installer in `wiring.rs`.
Adding a language means one entry in `checks/lint.rs`.

## Status

[Version 0.30.0](CHANGELOG.md) · Choose `change` (the default), `resume`, `history`, `hooks` or `impact` with `ariki guide --task`.
For example, run `ariki guide --task history --json` to get the next step for this checkout.
Read `action` in scripts and show `advice` to the reader.

Before using `ariki wt clean`, run `ariki wt clean --dry-run`. Cleanup keeps a checkout if Git warns during a file listing or if index flags such as `assume-unchanged` or `skip-worktree` can hide local changes. This includes sparse checkouts with skipped entries. Review those files separately. Ariki leaves the flags intact.

[Version 0.29.0](CHANGELOG.md) · `ariki wt clean` keeps worktrees that a process is using and those with [ignored files found nowhere else](https://ariki.tools/docs/guides/worktrees/#what-clean-keeps), such as `.env` or a local database. Preview with `--dry-run`.

[Version 0.28.0](CHANGELOG.md) · From a Git root, run `ariki stats --git-phases --checkout first=.` to [see which Git hooks recorded failures](https://ariki.tools/docs/reference/data-and-privacy/#git-hook-results) in the last seven days. A retry can add another event.

[Version 0.27.0](CHANGELOG.md) · Run `ariki graph callers parse --json` to [check the search status](https://ariki.tools/docs/reference/commands/#check-a-caller-search) before using the counts. A call named `parse` could belong to a different library. Partial and unavailable searches exit with a nonzero code.

[Version 0.26.0](CHANGELOG.md) · Compare [activity by checkout](https://ariki.tools/docs/reference/data-and-privacy/#compare-checkouts) with `ariki stats --checkout first=. --checkout second=../sample --days 7`. Run it from the first Git root and replace `../sample` with the second root. The report shows your aliases, so use public labels.

[Version 0.25.1](CHANGELOG.md) · When the progressive check finds added lines inside a duplicate block, Ariki shows the file path, the full block range and the first overlap.

[Version 0.25.0](CHANGELOG.md) · Run `ariki stats --current-checkout` to see activity recorded for this Git checkout. Omit both checkout filters for all local activity.

[Version 0.24.1](CHANGELOG.md) · Stop now resets its counter when it finds no differences from the session baseline among files with uncommitted changes. This can happen after a commit or after restoring files to `HEAD`. Later edits can trigger up to three consecutive blocks in the same session.

[Version 0.24.0](CHANGELOG.md) · Run `ariki ci --fresh --json --health-details` to see results and timings for Git base selection, Kimün checks and progressive RuboCop checks. The optional `health_checks` field leaves the verdict unchanged. Omit `--health-details` when sharing reports with older Ariki versions.

[Version 0.23.1](CHANGELOG.md) · Run `ariki stats` to upgrade an existing local telemetry database. Ariki creates new databases with owner-only permissions (0600) and tightens eligible older databases in place. If storage is unsafe, hooks keep their decisions and history may be incomplete.

[Version 0.23.0](CHANGELOG.md) · Use `ariki handoff --base origin/main` with a local CI report on stdin. A match only compares Git revisions. Run fresh checks before relying on the report.

[Version 0.22.0](CHANGELOG.md) · Review `ariki setup` before installing. Generic JSON and YAML alone no longer suggest Biome or Actionlint. Check the nearest package configuration and pins if a tool is absent. An incomplete plan exits nonzero. With `--yes`, Ariki can install tools for unaffected directories. Verify root lint separately.

[Version 0.21.0](CHANGELOG.md) · Use `ariki doctor --hooks --codex-inventory-stdin` to see each Ariki handler’s local timeout. Missing or invalid values appear as `unknown`. Check the client event before attributing a failure to a timeout.

[Version 0.20.0](CHANGELOG.md) · Use `ariki sync --check` to find missing hook registrations without changing the project. With `--json`, read `checked` and `not_detected` for scope. Exit 2 means the evidence is incomplete.

[Version 0.19.1](CHANGELOG.md) · Ariki reports when Biome 2 excludes an entire lint batch. Errors in included files still block the change. If no files were checked, missing or oversized inputs still block it too.

[Version 0.19.0](CHANGELOG.md) · Run `ariki knowledge check --against reference.md < guide.md` to compare IDs and values across two tables. You can translate descriptions and reorder rows. https://ariki.tools/docs/reference/commands/#knowledge

[Version 0.18.0](CHANGELOG.md) · Run `ariki knowledge check < rules.md` to compare the first table with the installed guard decisions. Review the examples separately. https://ariki.tools/docs/reference/commands/#knowledge

[Version 0.17.0](CHANGELOG.md) · Use `ariki explain guard.extra-deny` to understand a block. `ariki guard --json "CMD"` evaluates a command without running it and suggests a next step without printing the project pattern. https://ariki.tools/docs/reference/guard-rules/

[Version 0.16.1](CHANGELOG.md) · `ariki stats` now shows how long Git gates take. The time of a push includes its review.

[Version 0.16.0](CHANGELOG.md) · By default, `ariki init` asks agents to omit automatic AI credits from commits and PR or MR descriptions. Human credits and sign-offs stay intact. https://ariki.tools/docs/reference/configuration/#agent-attribution

Local CI reports every unavailable scanner and catches blank commands. Progressive health also works on full clones with Git older than 2.45.

Share test slots across terminals and projects on macOS and Linux. Only commands you start with `ariki run --resource tests --` join the queue. https://ariki.tools/docs/reference/commands/#test-queue

When building a Codex App Server client, opt in to `ariki doctor --hooks --codex-stream-stdin` for diagnostics during a session. Your client supplies the events. Ariki cannot attach to an existing terminal or recover earlier failures.

Projects with existing debt can prevent regressions while cleaning up gradually. Enable progressive checks per project. The default duplication ceiling stays at 5%.

With `progressive_duplication = true`, Ariki compares against the merge base and honors each snapshot’s `.gitignore`. Added lines in duplicate blocks fail even when the ratio falls. Independent Kimün limits still apply.

For progressive duplication, complexity and maintainability, a partial clone needs Git 2.45 or newer. With older Git, use a full clone. Ariki compares committed files without fetching missing blobs.

Use `ariki ci --strict --json` in automation. Strict CI and signoff require fresh results. When a tool is unavailable, local CI can return 0 with status `incomplete`. Strict mode exits 1 and Ariki refuses signoff. Review `skipped` for disabled or unconfigured checks.

Read every `unavailable` step in `ariki ci --json`. A failing health check can also report several scanners that could not run.

Enable `progressive_lint = ["rubocop"]` under `[gate]` only in repositories with Ruby, Prism and RuboCop. Ariki matches each finding within its class and method. Excluded files and incomplete comparisons fail the check. The full project lint command still runs.

See [Adopting Ariki with inherited debt](docs/PROGRESSIVE_QUALITY.md) for branch selection, examples and limitations.

Ariki checks each directory in the hook path for symbolic links. If you recognize a local Git setup such as Git LFS, review all its commands first. Use `ariki doctor --hooks --approve-commands ID` in your terminal to approve those exact settings for this checkout. Revoke with `ariki doctor --hooks --forget-commands`. An ID is offered only if every detected command matches a recognized Git LFS filter, plain ssh or plain gpg. The shell guard blocks direct approval requests when the agent client forwards them to Ariki.

[Version 0.5.1](CHANGELOG.md) improves `ariki graph impact`. If you delete a
module that other files still import, Ariki can show the missing path and the
files to review. A function with the same name in a different file can no
longer hide a removal. Confirm each notice with a test.

Pushes check changed
files by default. Set `push_scope = "project"` under `[gate]` to keep comparing
the project score. Tested end to end with Claude Code 2.1, git 2.56 and kimün 0.53; the
Codex, Antigravity and Cursor adapters follow their published hook schemas and need reports
from daily use.

### How we used Ariki on Ariki

[Explore the first 49 commits](https://ariki.tools/history/) or download the
[measurements](site/public/assets/history.csv). The Python prototype scored 89.18.
The first Rust commit scored 97.29 and v0.5.0 scored 98.48. Most of the difference
came with the rewrite. The eight commits labeled `fix` include one security fix.
These counts cannot establish a defect rate or isolate the effect of hooks.

In [PR #26](https://github.com/ariki-tools/ariki/pull/26), the first local draft
scored 97.8580 against a base of 98.3084. After an initial refactor the score
reached 98.3504. Running `ariki check --stage` by hand still caught four files
below the rules for new or modified files. We split the code by responsibility
and repeated the check. It passed at 98.4479 (commit `16e2ef3`).

All these scores were A++. Compare the numbers with kimün 0.53.0 and the same
configuration. The score describes structural properties of code. Tests and
human review still matter.

See [docs/WHY.md](docs/WHY.md) for the case in five claims, [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md) and [docs/TOOLING_RESEARCH.md](docs/TOOLING_RESEARCH.md) for the research
behind each decision and the tools ariki could add next and [docs/ROADMAP.md](docs/ROADMAP.md) for what comes next.

Contributions are welcome. Sign off each commit under the DCO (`git commit -s`). No CLA is required.
Each change requires independent AI review, passing checks and explicit maintainer
approval. There is no minimum wait. Changes affecting every user require an RFC.

[CONTRIBUTING.md](CONTRIBUTING.md) · [GOVERNANCE.md](GOVERNANCE.md) ·
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md). License: MIT.
