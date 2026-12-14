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

### One database, many layers

`.git/ariki/graph.db`, SQLite through the `rusqlite` ariki already ships (bundled, so FTS5 is
there). Never committed; rebuilt from scratch at any time.

```sql
files(path PRIMARY KEY, blob, lang, indexed_at)          -- blob = git object id
symbols(id, file, name, qualified, kind, start, end, signature, parent)
refs(id, file, line, name, kind, -- call | import | type | inherit
     target,                      -- symbols.id, NULL when unresolved
     confidence)                  -- exact | resolved | likely | name
imports(file, alias, module, target_file)
cochange(a, b, commits)                                  -- from git history
symbols_fts USING fts5(name, qualified, signature, doc)  -- lexical search
meta(key, value)                                         -- engine versions, last SCIP run
```

Every edge carries a confidence, and every consumer chooses its bar:

| Confidence | Where it comes from | Who acts on it |
|---|---|---|
| `exact` | a compiler-grade index (SCIP) | gates, review, API |
| `resolved` | the file's imports and qualifiers point to one definition | gates, review, API |
| `likely` | one candidate after scope rules (same file, same module, `self` in the same type) | review context, API |
| `name` | only the name matches | `ariki graph callers` on request; never a gate |

Gates act on `resolved` and up; that alone removes today's false callers and lets the stop
notice follow repeated names.

### Layer 1: syntax with scope (always on, milliseconds)

ast-grep already reads definitions and calls; the rules grow to read what disambiguates them:

- **Imports**, per language: `use a::b::{c, d as e}`, `from a.b import c`,
  `import { c } from "./b"`, Go import paths, Ruby `require_relative`. Resolved to files with
  each language's module rules (Rust `mod` tree and crate roots, Python packages and
  `pyproject` roots, TS relative paths and `tsconfig` paths, Go module path plus directory).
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

- **Co-change**: files (and, with the graph, functions) that change in the same commits,
  weighted by recency. "This file changes with `report.rs` in 80% of commits" is a strong hint
  that a change is incomplete, and a reviewer's best context.
- **Centrality**: personalized PageRank over call and import edges, seeded by the change, ranks
  what a change most likely affects; plain PageRank ranks the hubs a review should not miss.
- **Lexical search**: FTS5 with BM25 over names, signatures and doc comments; with identifier
  splitting (`parse_args` → `parse args`) it answers "where is retry handled?" without a model.
- **Tests that cover a function**: test files whose calls reach it (from the graph) or that
  change with it (co-change); the basis for affected-test selection later in the roadmap.

### Layer 4: embeddings (opt-in, never required)

For "find code like this" across names that share nothing, a small local embedding model over
function bodies, stored in SQLite (sqlite-vec, or SQLite's own vec1 once released; a
brute-force scan is enough for a single repository's few thousand functions). Off by default,
downloaded only when asked, and never consulted by a gate: it ranks context for reviews and
answers questions. Candidates measured on CPU: CodeRankEmbed int8 (137M parameters, 132 MB,
MIT) and smaller distilled code models.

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

1. Database and layer 1 with imports and scopes for Rust, Python and TypeScript; the stop
   notice and review move to it; `ariki graph` gains `--json` and confidences.
2. Co-change, ranking and FTS; `related` and `search`; the review context uses them.
3. `ariki mcp`.
4. SCIP ingestion for the languages with a stable indexer.
5. Commit check for dynamic languages, once phase 1's precision is measured.
6. Embeddings, if phases 2 and 3 leave questions they cannot answer.

## Alternatives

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
- **Latency**: incremental update under 50 ms for one changed file and under 1 s for a full
  build on a 100k-line repository; queries under 20 ms. Measured on every release.
- **In use**: from `ariki stats`, how often agents act on a graph notice (the next edit touches
  a named caller) versus finish without touching one; a notice nobody acts on is noise.
