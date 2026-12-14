# AGENTS.md

<!-- Read by every coding agent on every request: each line costs tokens, forever.
     Write only what the code cannot tell. Keep it under ~200 lines; put area-specific
     rules in a nested AGENTS.md (api/AGENTS.md, web/AGENTS.md…). Measure: km docs context -->

## What this is
<!-- One or two sentences: what the software does and for whom. -->

## Commands
<!-- The project's tasks live in the justfile; list them with `just --list`. -->
- Test / lint / format: `just test` · `just lint` · `just fmt`
- One test: `…`
- The whole CI, locally: `just ci` (or `ariki ci`)

## Rules the code does not show
<!-- Architecture boundaries, invariants, things that look wrong but are on purpose. -->
- …

## How we work (ariki)
- Never commit to main: start each change with `ariki wt new <short-name>` and work in the
  folder it prints. `ariki wt sync` keeps it current; `ariki wt clean` removes merged ones.
- Every edit is formatted for you by the project's formatter (never format by hand), then
  checked: linters, and functions above cognitive complexity 15 are flagged.
- When you finish, the changes of your session are gated against HEAD; a commit gates only
  the stage; a push runs the code-health gates and `just lint`, `just test`.
- Never bypass hooks (`--no-verify`, `core.hooksPath`, `HUSKY=0`). Fix what they report.
- Ask tools for compact output: `km <cmd> --format short` (or `json` to parse).
- Commits follow Conventional Commits: `type(scope): summary`.

## Do not
- Read or print secrets (`.env`, keys, credentials).
- Rewrite shared history (`push --force` without lease, protected branches).
