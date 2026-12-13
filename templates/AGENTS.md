# AGENTS.md

<!-- Read by every coding agent on every request: each line costs tokens, forever.
     Write only what the code cannot tell. Keep it under ~200 lines; put area-specific
     rules in a nested AGENTS.md (api/AGENTS.md, web/AGENTS.md…). Measure: km docs context -->

## What this is
<!-- One or two sentences: what the software does and for whom. -->

## Commands
<!-- The exact commands. Agents guess wrong without them. -->
- Build: `…`
- Test (all / one): `…` / `…`
- Lint and format: `…`

## Rules the code does not show
<!-- Architecture boundaries, invariants, things that look wrong but are on purpose. -->
- …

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
