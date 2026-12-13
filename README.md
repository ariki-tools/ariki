# ariki

**Quality gates, guardrails and observability for coding agents.** One install wires Claude Code,
Codex, Antigravity (`agy`) and Cursor, plus git itself, so that everything an agent writes is
checked as early and as cheaply as possible, and nothing below your bar gets pushed.

*Ariki* is Rapa Nui for *chief*: the one who keeps the whole crew working well. It is built on
[kimün](https://kimun.tools) (`km`), the fast code-health analyzer, and fits next to
[lonko](https://github.com/lnds/lonko), the TUI that watches Claude Code sessions.
Website: [ariki.tools](https://ariki.tools) · [Leer en español](LEEME.md).

```
Opus 5.5/high · ctx 38% · $2.41 · cache 93% · 5h 41% · 7d 12%
⎇ feat/billing ±4 · km A 91.7 · change ✗2 · stage ✓ · push ✓
```

## Feedback in tiers: narrowest and fastest first

| Tier | When | What runs | Typical time |
|---|---|---|---|
| 0 · edit | the agent writes a file | linters for that file · functions above cognitive complexity 15 (`km cogcom`) | ~25 ms + linter |
| 1 · change | the agent says it is done (Stop hook) | the uncommitted changes vs HEAD: linters, secrets, kimün per file and per function | < 1 s |
| 1 · stage | `git commit` | **only the stage**, exactly what the commit will hold, vs HEAD | < 1 s |
| 2 · push | `git push` | full kimün vs the base of the push: score trend and floor, duplication, infra security smells, dead doc links, agent-context budget, impact · your lint and tests | seconds |
| 3 · review | push, when the risk calls for it | agentic review: none, one fast model, or a panel of vendors in parallel | 0 – minutes |
| 4 · CI | pull request | tier 2 again, as the source of truth | — |

The stage gate materializes each staged file from the index and from HEAD into temporary
directories and compares them file by file and function by function. A file fails when it gets
worse and ends below the project score; a function fails when it crosses the complexity limit or
grows while above it. Untouched code, deletions and unstaged work can never fail it.

When a gate fails inside an agent, the findings go back to the model (capped, to save tokens) and
it keeps working until they are fixed. It is never trapped: after three blocked stops in a row it is
let go. A hook that fails for ariki's own reasons lets the agent through and says so.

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
sensitive paths (auth, crypto, migrations, CI, infra, payments), callers without tests
(`km impact`), and the drop in kimün score. Then:

- risk < 25: static gates only, no tokens spent;
- risk < 60: one agent, fast model (`claude` with `haiku` by default);
- risk ≥ 60: every configured agent (`claude`, `codex`, `agy`, `cursor`), deep model, in parallel.

Each CLI runs headless and read-only with the same prompt; answers are saved under
`.git/ariki/reviews/`. A finding at `block_on` severity (default `critical`) blocks the push.

## Observability

Every hook, gate and review is logged to a local SQLite database (`~/.local/share/ariki/ariki.db`),
and the status line records what each Claude Code session costs. Nothing leaves your machine.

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

Requirements: git (2.54+ for named hooks) and kimün (0.53+). ariki is a single binary.

```bash
brew install ariki-tools/tap/ariki     # also installs kimün
ariki setup --yes                      # git, kimün, gitleaks and your languages' linters (Homebrew or cargo, never sudo)
cd your-repo && ariki init             # wires git and every agent CLI it finds
ariki doctor                           # what is installed, what is wired
ariki statusline --install             # optional: the status line in ~/.claude/settings.json
```

Without Homebrew: `curl -fsSLO https://ariki.tools/install.sh && sh install.sh` downloads the
binary for your machine and refuses it if its checksum does not match. From source:
`cargo install --git https://github.com/ariki-tools/ariki`.

`ariki init` is idempotent and never clobbers: it only replaces entries that already call
`ariki hook`. It writes:

| File | Commit it? | What |
|---|---|---|
| `.ariki.toml` | yes | thresholds and switches, all optional ([defaults](templates/ariki.toml)) |
| `.ariki/hooks.gitconfig`, `.ariki/git-hook` | yes | named git hooks `ariki-stage`, `ariki-commit-msg`, `ariki-push` |
| `.kimun.toml` | yes | kimün calibrated to your code (`km init`) |
| `.claude/settings.json` | yes | SessionStart, PreToolUse(Bash), PostToolUse(Edit/Write), Stop |
| `.codex/hooks.json` | yes | same events; trust them once with `/hooks` in Codex |
| `.agents/hooks.json` | yes | Antigravity CLI |
| `.cursor/hooks.json` | yes | beforeShellExecution, afterFileEdit, stop |
| `AGENTS.md`, `CLAUDE.md` | yes | only if missing: one source of truth, `CLAUDE.md` imports it |
| `.github/workflows/ariki.yml` | yes | with `--ci`: tier 2 on every pull request |

Each contributor runs `ariki init` once (it adds the `include.path` to their local `.git/config`).
Without ariki installed, the hooks print a note and let the commit through; CI still checks.

## Configuration

`.ariki.toml` holds only what you change; everything else comes from the commented
[defaults](templates/ariki.toml). Unknown keys are errors, so a typo never turns a gate off.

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
git ──named hook──▶ .ariki/git-hook ──▶ ariki git <event> ──▶ gates ──▶ review (by risk)
```

| Module | Role |
|---|---|
| `adapters` | what each CLI sends and expects (Claude Code, Codex, agy, Cursor) |
| `hooks` | the policy per event; never knows a CLI's dialect |
| `guard/` | rules for shell commands: `git` (hooks, history) and `shell` (catastrophes, secrets) |
| `checks/` | `lint` by language, `kimun` facts, `snapshot` gate on the stage or working tree |
| `gates/` | tier 1 (change, stage), `commit` messages, `push` (tier 2) |
| `review/` | `risk` score and routing, the `panel` of headless agents |
| `statusline/`, `telemetry/` | the status line; local SQLite events and `ariki stats` |
| `install/`, `wiring` | `init`, named git hooks, scaffolding, `doctor`; agent hook files |

Adding a CLI means a parser and its answers in `adapters.rs` plus an installer in `wiring.rs`.
Adding a language means one entry in `checks/lint.rs`.

## Status

Version 0.2, early; the first public release is 0.3. Tested end to end with Claude Code 2.1, git 2.56 and kimün 0.53; the Codex,
Antigravity and Cursor adapters follow their published hook schemas and need reports from daily
use. ariki holds itself to its own gates: kimün grade **A++** (97.3), 47 tests, clippy with
warnings as errors. See [docs/WHY.md](docs/WHY.md) for the case in five claims, [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md) for the research
behind each decision and [docs/ROADMAP.md](docs/ROADMAP.md) for what comes next.

Contributions welcome: [CONTRIBUTING.md](CONTRIBUTING.md) · [GOVERNANCE.md](GOVERNANCE.md) ·
[CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) · [SECURITY.md](SECURITY.md). License: MIT.
