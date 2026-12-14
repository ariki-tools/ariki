# 0001: A local code graph that knows which function a call reaches
- Status: proposed

## Motivation

ariki's first code graph (0.4) matches calls to functions by name, with ast-grep, and keeps no
index. It is fast and never stale, but a name is not a function. Measured on ariki's own
source (Rust, December 2026):

- 667 functions under 580 names: 55 names are defined more than once (`git`, `line` and
  `command` five times each; `parse`, `scan` and `read` four times).
- 1,959 calls reach a name the project defines; 711 of them (36%) reach one of those repeated
  names. The graph does not follow them, so a changed `parse` goes unreported.
- 2,456 more calls reach the standard library or dependencies (`.ok()`, `.len()`, `.join()`),
  and some share a name with a project function: matched by name, they are false callers.

Gates that cry wolf get ignored, and gates that miss get distrusted. To answer "what does this
change reach?" well enough to gate on it, ariki has to resolve a call to the one function it
reaches, or say how sure it is. The same answer is what an agent needs before it edits, and
what an ariki API or MCP server would serve.

Most tools that resolve calls precisely run a server: a language server per language
(Serena), a daemon that keeps an index warm (codebase-memory-mcp, CodeGraph), or a hosted
index (Sourcegraph, Glean). ariki runs inside every hook and must start in milliseconds, so
this RFC proposes the same precision without a resident process: an index in SQLite, updated
by content hash, built from layers that each say how sure they are.

## Design

### What kimün already knows, and what ariki adds

ariki orchestrates tools; the graph must not rebuild what kimün measures. kimün 0.53 already
gives, as JSON:

- `km deps`: the resolved import graph between files (319 edges on ariki, Rust `mod` and `use`
  followed), with cycles and fan-in and fan-out.
- `km tc`: temporal coupling, the files that change together and how strongly.
- `km impact`: a change's blast radius by file, function by function for Python and Elixir.
- `km docs stale` and `km docs context`: documents behind the code they describe, and the
  token cost of the agent's context files.

What is missing is the step from file to function: which definition a call reaches, and how
sure that is. ariki adds only that, and takes the rest from kimün: a call in file A can only
reach a function defined in A or in a file A imports (`km deps`), which is most of what
"resolved" needs. Function-level resolution is also worth proposing to kimün upstream, where
every kimün user would gain it; until then ariki keeps it in its own index.

### One database, many layers

`.git/ariki/graph.db`, SQLite through the `rusqlite` ariki already ships (bundled, so FTS5 is
there). Never committed; rebuilt from scratch at any time.

```sql
files(path PRIMARY KEY, blob, lang, indexed_at)          -- blob = git object id
symbols(id, file, name, qualified, kind, start, end, signature, parent)
refs(id, file, line, name, kind, -- call | import | type | inherit
     target,                      -- symbols.id, NULL when unresolved
     confidence)                  -- exact | observed | resolved | likely | name
imports(file, alias, module, target_file)
cochange(a, b, commits, strength)                        -- from km tc
deps(from_file, to_file, kind)                           -- from km deps
symbols_fts USING fts5(name, qualified, signature, doc)  -- lexical search
meta(key, value)                                         -- engine versions, last SCIP run
```

Every edge carries a confidence, and every consumer chooses its bar:

| Confidence | Where it comes from | Who acts on it |
|---|---|---|
| `exact` | a compiler-grade index (SCIP) | gates, review, API |
| `observed` | a test run reached it (per-test coverage, layer 4) | gates, review, API |
| `resolved` | the file's imports and qualifiers point to one definition | gates, review, API |
| `likely` | one candidate after scope rules (same file, same module, `self` in the same type) | review context, API |
| `name` | only the name matches | `ariki graph callers` on request; never a gate |

Gates act on `resolved` and up; that alone removes today's false callers and lets the stop
notice follow repeated names.

### Layer 1: syntax with scope (always on, milliseconds)

ast-grep already reads definitions and calls; the rules grow to read what disambiguates them:

- **Imports**: which files a file imports comes from `km deps`, which already applies each
  language's module rules. ast-grep adds what kimün does not keep: the names an import brings
  in and their aliases (`use a::b::{c, d as e}`, `from a.b import c`, `import { c as d }`), so
  a call to `e` resolves to `d` in `a/b`.
- **Qualifiers**: `crate::util::git`, `checks::lint`, `module.func`, `pkg.Func`.
- **Enclosing scope**: the `impl` or class a method sits in, so `self.parse()` and
  `Self::parse` resolve to the type's own method.
- **Receivers we cannot type** (`x.parse()` on an unknown `x`) stay `likely` when exactly one
  method of that name exists in the project and `name` otherwise; a name the standard library
  is known to use (`ok`, `len`, `join`, `get`, `iter`) is never promoted from `name`.

Kept fresh by content: `git ls-files -s` (and the working tree's hashes for changed files)
gives each file's blob; only files whose blob changed are re-read, in one ast-grep run. On
ariki that is the full repository in ~50 ms and a typical edit in a few. No watcher, no daemon:
every hook brings the index up to date with what it is about to read.

### Layer 2: compiler-grade (opt-in, when an indexer is there)

When a SCIP indexer for the project's language is installed or pinned in mise
(rust-analyzer `scip`, scip-typescript, scip-python, scip-go, scip-java, scip-ruby,
scip-clang), ariki runs it in the background: after a commit and when a session starts, never
inside a gate. Its occurrences are loaded into `symbols` and `refs` with confidence `exact`,
keyed by the commit they describe. Files changed since then fall back to layer 1 until the next
run. The gate never waits for it: it uses the best answer available now.

SCIP is a protobuf file; reading it needs the `scip` crate or a small hand-written decoder of
the few messages ariki uses. The second keeps dependencies few.

### Layer 3: statistics, not models

What git and the graph already know, computed in SQL or in a few lines of Rust:

- **Co-change**: from `km tc`, files that change in the same commits; with the graph, the
  functions in them. "This file changes with `report.rs` in 80% of commits" is a strong hint
  that a change is incomplete, and a reviewer's best context.
- **Centrality**: personalized PageRank over call and import edges, seeded by the change, ranks
  what a change most likely affects; plain PageRank ranks the hubs a review should not miss.
- **Lexical search**: FTS5 with BM25 over names, signatures and doc comments; with identifier
  splitting (`parse_args` → `parse args`) it answers "where is retry handled?" without a model.
- **Tests that cover a function**: test files whose calls reach it (from the graph) or that
  change with it (co-change); the basis for affected-test selection later in the roadmap.

### Layer 4: what ran (observed, from the project's own runs)

Static resolution says what a call can reach; a run says what it did. ariki does not
instrument code: it reads the coverage the project's tests already produce, in the formats
every ecosystem writes (LCOV, Cobertura XML, coverage.py's SQLite data, llvm-cov JSON, Go's
cover profiles), and attaches it to the graph:

```sql
coverage(file, line, hits, test)  -- test is NULL for a whole-suite run
runs(id, tree, tool, at)          -- which tree and command produced it
```

- **Heat per function**: lines hit, by function, so the graph knows which code the tests reach
  and which they never touch. A heat map is `km map` coloured by coverage: kimün maps
  files by score, hotspots, churn, age, knowledge and cycles today but reads no coverage, so
  the RFC proposes `--color-by coverage` upstream rather than a second renderer in ariki.
- **Which tests run which code**: where the runner records it per test (coverage.py dynamic
  contexts, `pytest --cov-context=test`, the data pytest-testmon keeps), edges from tests to
  functions with confidence `observed`. That is the precise base for running only the tests a
  change reaches, the way pytest-testmon and Datadog's Test Impact Analysis do; elsewhere the
  static graph and co-change stand in, with a lower confidence.
- **Lines a change adds that no test runs** (diff coverage, as diff-cover reports it): the
  strongest test signal a push gate can give an agent, because it names the exact lines.
- **What runs in production** (later, opt-in): sampled traces or profiles the project already
  exports (OpenTelemetry, pprof) mark the functions users hit, so a change to them raises the
  review's risk. Codecov's Impact Analysis did this as a hosted service and is being sunset;
  here it would read local files and send nothing.

A run is expensive (tests with instrumentation take what they take), so coverage is never
collected inside edit, stop or commit. It comes from `ariki ci`, from the push gate's own test
run, or from the project's CI artifacts, keyed by the tree it measured; gates use it only for
that tree or note that it is older.

### Layer 5: embeddings (opt-in, never required)

For "find code like this" across names that share nothing, a small local embedding model over
function bodies, stored in SQLite (sqlite-vec, or SQLite's own vec1 once released; a
brute-force scan is enough for a single repository's few thousand functions). Off by default,
downloaded only when asked, and never consulted by a gate: it ranks context for reviews and
answers questions. Candidates measured on CPU: CodeRankEmbed int8 (137M parameters, 132 MB,
MIT) and smaller distilled code models.

### The context in the code

Code carries its own instructions: doc comments state a function's contract, module headers
state why the module exists, AGENTS.md files state rules per directory. The index keeps each
symbol's doc comment and each file's header (in `symbols.doc` and `symbols_fts`), so:

- `ariki graph symbol X` and the MCP tool return a function's contract with its callers, on
  request: the agent pulls what it needs instead of every session paying for it in tokens.
- The stop notice can name a re-signed function whose doc comment still describes the old
  parameters (doc drift), alongside its callers.
- `km docs stale` already finds documents behind the code; at push, ariki can name the
  documents the push leaves behind (the push gate checks dead links today).
- Documents name code: a symbol in backticks (`` `parse` ``, `` `checks::lint` ``) resolves
  through the graph like a call. A re-signed or removed function then names the documents
  that mention it, the same way it names its callers. Swimm sells this coupling as a hosted
  product; here it falls out of the graph.
- Examples that run are documentation that cannot drift: Rust doctests and Python doctests are
  tests, and their coverage counts like any other.

### Where each piece runs

The goal is the right check in the right tier: cheap and frequent next to the agent, expensive
where it is worth the wait, and heavy work done ahead of time so no gate pays for it.

| Where | Budget | Graph work |
|---|---|---|
| `ariki init` | one-off, in the background | first full build: layer 1, `km deps`, `km tc`; SCIP if an indexer is there |
| edit | ~25 ms | refresh the edited file's rows (blob changed); nothing else |
| stop | < 1 s | callers left behind at `resolved` and up, with doc drift |
| commit | < 1 s | in Python, Ruby and JS, a removed or re-signed function with `resolved` callers left fails |
| background (after a commit, at session start) | minutes, never waited on by edit, stop or commit | SCIP indexing, `km tc` refresh, coverage from `ariki ci` or CI artifacts, embeddings if enabled; results keyed by commit or tree |
| push | seconds to minutes: worth it | the tests the change reaches (per-test coverage, else graph and co-change), then the lines the change adds that no test ran; `exact` callers when the SCIP run for HEAD is ready, waiting for it up to a budget |
| CI | whatever it takes | the full index and suite, from scratch |

Background work follows one rule: it writes results keyed by the commit or tree it describes,
and a gate uses them only when they match what it judges, as `ariki ci` already caches by tree.
A gate never trusts a stale result and never blocks on a missing one, except at push, where
waiting a bounded time for a precise answer is worth it.

### What uses it

- **Stop notice and review** (0.4's graph): callers at `resolved` and up; the review prompt
  also gets co-changing files and the top-ranked affected functions.
- **A commit check for dynamic languages**: a removed or re-signed Python, Ruby or JS function
  with `resolved` callers left behind fails the commit, where no compiler would.
- **`ariki graph`**: `callers`, `callees`, `impact`, `related` (co-change and rank),
  `search` (FTS), `symbol` (definition, signature, callers, tests), each with `--json` and the
  confidence of every edge.
- **`ariki mcp`**: the same queries as MCP tools over stdio, plus `ready` (run the change gate
  now and answer "is this ready?"). One process per session, started by the agent CLI; it opens
  the database, it does not keep it warm. The JSON-RPC it needs is small enough to write without
  a framework.

### Phases

1. Database and layer 1 with imports (from `km deps`) and scopes for Rust, Python and
   TypeScript; the first build at `ariki init`, in the background; the stop notice and review
   move to it; `ariki graph` gains `--json` and confidences.
2. Co-change from `km tc`, ranking, FTS and doc comments; `related`, `search` and `symbol`;
   the review context uses them; affected tests at push.
3. `ariki mcp`.
4. SCIP ingestion for the languages with a stable indexer.
5. Coverage: ingest LCOV, Cobertura, coverage.py and llvm-cov data; heat per function; diff
   coverage at push; per-test edges where the runner records them; `--color-by coverage`
   proposed to kimün.
6. Commit check for dynamic languages, once phase 1's precision is measured.
7. Production heat from exported traces or profiles, and embeddings, if the earlier phases
   leave questions they cannot answer.

## Alternatives

- **Tag indexers** (universal-ctags, GNU Global, the repository map of Aider, which ranks
  tree-sitter tags with PageRank): fast and serverless, but matched by name, the problem this
  RFC solves.
- **Build-integrated indexes** (Kythe at Google, Glean at Meta): precise across a monorepo, but
  they need the build wired in and a server to query.
- **Query engines** (CodeQL, Joern's code property graph): precise and expressive, but minutes
  per database and, for CodeQL, a license that covers open-source and research code only.
- **Keep name matching and widen the skip rules.** Cheap, but it buys precision by answering
  less: today it already skips 36% of calls to project functions.
- **Stack graphs** (GitHub's name-resolution rules on tree-sitter): the right idea and
  incremental by design, but the repository was archived in September 2025, and writing the
  rules per language is the expensive part.
- **A language server per language** (Serena's approach): precise, but a resident process per
  language and seconds to start; it cannot serve a 25 ms hook.
- **Adopt an indexer with a daemon** (codebase-memory-mcp, CodeGraph): mature, but a background
  process per machine, installers that rewrite agent configuration, and for CodeGraph a bundled
  Node runtime and usage telemetry.
- **SCIP only**: exact, but minutes on a large project, one indexer per language, and nothing
  for a language without one. It is layer 2 here, not the foundation.
- **Instrument the code ourselves** (a tracer per language for runtime call graphs): exact for
  one run, but a tracer per runtime, real overhead, and a maintenance burden ariki does not
  need while every ecosystem already writes coverage files.
- **A hosted test-impact or runtime service** (Datadog Test Impact Analysis, Codecov's Impact
  Analysis): the same ideas, but the data leaves the machine.
- **Embeddings first**: good at "similar", poor at "who calls this exactly", and a model
  download for every user. Layer 4, opt-in.

## How we will measure it

- **Precision and recall of callers**, against SCIP as ground truth on ariki (rust-analyzer)
  and on two public projects in Python and TypeScript: per confidence level, the share of
  reported callers that are real and of real callers that are reported. Phase 1 is done when
  `resolved` and up reaches 95% precision and covers at least 80% of the calls name matching
  skips today.
- **Planted changes**: a corpus of removed and re-signed functions in each language; the stop
  notice must name every caller left behind at `resolved` and up, and no false one.
- **Tests selected**: on ariki and one Python project, the tests chosen from per-test coverage
  and from the static graph against the full suite: how often the selection misses a failing
  test (it must not), and how much time it saves.
- **Latency**: incremental update under 50 ms for one changed file and under 1 s for a full
  build on a 100k-line repository; queries under 20 ms. Measured on every release.
- **In use**: from `ariki stats`, how often agents act on a graph notice (the next edit touches
  a named caller) versus finish without touching one; a notice nobody acts on is noise.
