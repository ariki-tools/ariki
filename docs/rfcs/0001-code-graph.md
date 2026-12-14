# 0001: Know-your-code gates: kimün resolves, ariki gates
- Status: proposed

## Motivation

ariki's first code graph (0.4) matches calls to functions by name, with ast-grep. A name is not
a function. Measured on ariki's own source (Rust, December 2026):

- 667 functions under 580 names: 55 names are defined more than once (`git`, `line` and
  `command` five times each; `parse`, `scan` and `read` four times).
- 1,959 calls reach a name the project defines; 711 of them (36%) reach one of those repeated
  names, which the graph does not follow, so a changed `parse` goes unreported.
- 2,456 more calls reach the standard library or dependencies (`.ok()`, `.len()`, `.join()`);
  some share a name with a project function and become false callers.

kimün already answers the neighbouring question, "what does this change reach?", in `km
impact`, from files and git, with no index and no server (49 ms on ariki):

- the files that use what changed, through its import graph (`km deps`: Rust, Go, Python,
  JavaScript and TypeScript, Ruby, Elixir, Java, C#, C and C++, Terraform);
- for Elixir and Python, narrowed to the functions the change touches, and a public function
  removed from a file that remains, with the files that still call it ("since they break");
- the dependent files no test reaches, and the files that usually change with the diff.

For other languages it falls back to files: a change to one function of ariki's `util.rs`
"reaches" 79 of 93 source files, because Rust "does not tell functions" there. Dart is not read
at all.

Gates that cry wolf get ignored, and gates that miss get distrusted. The gap is not a second
engine in ariki: it is function-level resolution in kimün for the languages ariki's users write,
and gates in ariki that read it.

## Design

### The split

- **kimün computes facts**: which function a call reaches, what a change removes or re-signs,
  which tests and runs reach what, documents behind the code. Stateless and fast; every kimün
  user gains them.
- **ariki decides and delivers**: which fact gates which tier, what the agent hears and when,
  caching expensive results by tree, and serving it all to agents (CLI and MCP).

ariki reads kimün in the leanest format that carries what the next step needs: `--format
short` or `terse` for a verdict, and for lists a format with one record per line and fixed
fields, cheap to split for ariki and cheap in tokens when an agent reads it. JSON stays for
what needs nesting. (`km deps --format json` spends about 180 bytes per edge on fields the
graph does not need.)

### Work in kimün (upstream)

- **K1 · functions for Go, Rust, JavaScript and TypeScript** in `km impact`, as Python and
  Elixir have them: per language, the public names a file defines with their signatures, and the
  calls a file makes, resolved through the imports and qualifiers the import graph already
  reads (`pkg.Func`, `crate::a::b`, `import { f as g }`). Then:
  - narrowing: a change reaches only the callers of the functions it touches;
  - origins: a function **removed** or **re-signed** (its parameters changed), listed with each
    call site left behind (file, line, enclosing function);
  - where resolution is not certain, the radius says so (a whole file, as today), never a guess
    presented as a fact.
- **K2 · Dart** in `km deps` and `km impact`: `import`/`export` by `package:` URI (to `lib/`
  through the nearest `pubspec.yaml`) and relative path, `part` and `part of`; then K1's
  functions.
- **K3 · a lean list format**: one record per line, fields separated by tabs, for the lists
  of `deps`, `tc` and `impact` (edges, pairs, call sites, unprotected files).
- **K4 · coverage**: read the files test runs already write (LCOV, Cobertura XML, coverage.py's
  SQLite with its per-test contexts, llvm-cov JSON, Go cover profiles). Then a test protects
  what it ran, not what it is named after; `km impact` reports the lines a change adds that no
  test ran (diff coverage); `km map --color-by coverage` draws the heat map; where the runner
  records it per test, which tests run which functions.
- **K5 · duplicates**: leave import and package headers out of `km dups`
  ([lnds/kimun#326](https://github.com/lnds/kimun/issues/326)).
- **K6 · documents that name code**: a symbol in backticks in a document (`` `parse` ``,
  `` `checks::lint` ``) resolves like a call, so `km docs stale` and the removed and re-signed
  origins of K1 name the documents that mention them.
- **Later · exact resolution**: read a SCIP index when the project has an indexer
  (rust-analyzer, scip-typescript, scip-python, scip-go, scip-dart) and prefer it to K1's
  syntax.

### Work in ariki

- **A1 · stop and review read kimün.** The stop notice names the call sites K1 lists for
  removed and re-signed functions, once per session as today, with the doc comments that still
  describe the old signature; the review prompt gets the same, and the dependent files no test
  reaches. ariki's ast-grep matcher stays only for languages kimün does not narrow yet, and goes
  when they all are.
- **A2 · a commit check for dynamic languages.** In Python, Ruby, JavaScript and Dart, a
  removed or re-signed function with call sites left behind fails the commit: no compiler will.
- **A3 · tests at push.** Run the tests the change reaches (per-test coverage from K4, else the
  protection `km impact` reports), then report the lines the change adds that no test ran.
- **A4 · background work keyed by tree.** A coverage run or a SCIP index takes what it takes;
  ariki runs it after a commit or when a session starts, stores the result by the tree it
  measured (as `ariki ci` caches today), and a gate uses it only for that tree.
- **A5 · `ariki mcp`.** The same facts as MCP tools over stdio (callers, impact, what tests
  cover a function, its doc comment), plus `ready`: run the change gate and answer "is this
  ready?". One process per session, no warm state: each answer is a kimün call or a gate run.

### The context in the code

Doc comments state a function's contract; module headers state why a module exists; AGENTS.md
files state rules per directory. The agent pulls them when it needs them (through `ariki graph`
and MCP) instead of every session paying for them in tokens. A re-signed function whose doc
comment still describes the old parameters is named with its callers (A1), and documents that
mention changed code are named at push (K6 with `km docs stale`).

### Where each piece runs

The right check in the right tier: cheap and frequent next to the agent, expensive where the
wait is worth it, and heavy work done ahead of time.

| Where | Budget | Know-your-code work |
|---|---|---|
| edit | ~25 ms | none beyond today's checks |
| stop | < 1 s | `km impact` on the session's changes: removed and re-signed functions with call sites left behind, doc drift |
| commit | < 1 s | in dynamic languages, those call sites fail the commit (A2) |
| background (after a commit, at session start) | minutes, never waited on by edit, stop or commit | coverage runs, a SCIP index when there is an indexer, results keyed by tree (A4) |
| push | seconds to minutes: worth it | the tests the change reaches, then its lines no test ran (A3); documents behind the code |
| CI | whatever it takes | the full suite and coverage, from scratch |

No resident index: kimün reads files and git in tens of milliseconds. ariki's SQLite holds only
what is expensive to recompute, keyed by tree (coverage, SCIP results), next to its telemetry.

### Order

Driven by the languages in daily use first:

1. K1 for Go, and K2 Dart, each with K3's lean format for what they list.
2. A1: the stop notice and review read kimün for Go, Dart, Python and Elixir.
3. K1 for Rust and TypeScript; A1 covers them; ariki's ast-grep matcher goes.
4. K4 coverage and A3 tests at push; A4 background runs.
5. A2 commit check; K6 documents; K5 duplicates.
6. A5 `ariki mcp`.
7. SCIP, and embeddings only if questions remain that facts cannot answer.

## Alternatives

- **A graph engine inside ariki** (this RFC's first draft: tree-sitter parsing and a SQLite
  index in ariki): duplicates kimün's import graph and parsers, and only ariki users would gain
  it.
- **Tag indexers** (universal-ctags, GNU Global, Aider's repository map): fast, matched by name.
- **Name-resolution rules** (GitHub's stack graphs): the right idea, archived in September 2025.
- **Language servers** (Serena) and **SCIP indexers**: precise, but a server per language or
  minutes per run; SCIP is the later exact layer here, not the base.
- **Build-integrated indexes and query engines** (Kythe, Glean, CodeQL, Joern): precise, but a
  build integration or a server, and for CodeQL a license for open-source and research code only.
- **Daemon products** (codebase-memory-mcp, CodeGraph): a background process per machine and
  installers that rewrite agent configuration.
- **Instrumenting code ourselves**, or **hosted test-impact and runtime services** (Datadog Test
  Impact Analysis, Codecov's Impact Analysis, now being sunset): the coverage files every
  ecosystem writes give the same facts locally.
- **Embeddings first**: good at "similar", poor at "who calls this exactly".

## How we will measure it

- **Precision and recall of call sites** per language, against SCIP as ground truth (ariki with
  rust-analyzer, and public projects in Go, Dart, Python and TypeScript): a call site K1 lists
  must be real (target 95%), and K1 must list at least 80% of the real ones.
- **Radius**: on ariki's planted change to one function of `util.rs`, the files reached drop
  from 79 of 93 to the files that call that function.
- **Planted changes**: a corpus of removed and re-signed functions per language; the stop notice
  names every call site left behind and no false one.
- **Latency**: `km impact` on a session's changes stays under 200 ms on a 100k-line repository.
- **Tests at push**: the tests selected never miss a failing test on the corpus, and the time
  saved against the full suite is reported.
- **In use**: from `ariki stats`, how often the next edit after a notice touches a named call
  site; a notice nobody acts on is noise.
