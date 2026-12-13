# AGENTS.md

## What this is
ariki: quality gates, guardrails and observability for coding agents (Claude Code, Codex,
Antigravity, Cursor) and git, on top of kimün (`km`). Python 3.11+, standard library only.

## Commands
- Run from the checkout: `./bin/ariki <cmd>`
- Test (all / one): `python3 -m unittest discover -s tests -t .` / `python3 -m unittest tests.test_guard`
- Lint and format: `ruff check ariki tests bin/ariki` · `ruff format ariki tests bin/ariki`
- Health: `km score --format short` (keep the project at A- or better)

## Rules the code does not show
- No third-party dependencies, ever: ariki runs inside every hook, on every machine.
- Hooks fail open on ariki's own errors and never trap an agent (stop budget in `hooks.py`).
- Everything sent back to a model goes through `util.cap`.
- Agent-specific JSON lives only in `adapters.py` (input and answers) and `wiring.py` (hook
  files). Policy (`hooks.py`, `guard.py`, `gates.py`) must not know any CLI's dialect.
- A guard rule ships with tests of what it blocks and of what it must let through.
- Nothing leaves the machine: telemetry is local SQLite unless the user configures OTel.
- GitHub Actions are pinned to a commit SHA (kimün's infra gate fails otherwise).

## Quality gates (ariki + kimün)
- Every edit is checked: linters, and functions above cognitive complexity 15 are flagged.
- When you finish, your uncommitted changes are gated against HEAD; a commit gates only
  the stage; a push runs full kimün (score, duplication, infra, docs) and the tests.
- Never bypass hooks (`--no-verify`, `core.hooksPath`, `HUSKY=0`). Fix what they report.
- Ask tools for compact output: `km <cmd> --format short` (or `json` to parse).
- Commits follow Conventional Commits: `type(scope): summary`.

## Do not
- Read or print secrets (`.env`, keys, credentials).
- Rewrite shared history (`push --force` without lease, protected branches).
