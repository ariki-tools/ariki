# 0011: Check shell commands in context
- Status: proposed

## Motivation

A developer writes `if (probe) then build; fi`. A guard needs to check
both programs even though only one might run. A developer writing
`echo 'probe; build'` is passing text to one program. Confusing these
cases either interrupts ordinary work or misses a decision.

In [0.15.0](https://github.com/ariki-tools/ariki/tree/12803a1/src/guard),
the guard evaluates the original line and, when relevant, a version
with continuations joined. It splits on selected separators and separately
checks literal queue invocations. That split does not represent shell
grammar. Preserve the existing checks while testing a structural alternative.

The first phase measures missed commands. It also records false positives
but cannot remove a prompt or denial. Correcting a mistaken legacy match
would require a separate policy review with paired tests.

This proposal changes no defaults, dependencies, hook protocol or configuration.
It covers commands forwarded by a client. A terminal user can use the same
policy through `ariki guard`. The guard cannot observe arbitrary terminal activity.

## Design

### Separate syntax, policy and client behavior

1. Parse an in-memory buffer without executing code, expanding variables,
   sourcing files, reading shell profiles or resolving aliases. If the caller
   already supplies an argument vector, keep its argument boundaries. Never
   join those arguments into shell source.
2. Translate syntax into a bounded list of possible commands. Keep the
   byte range, parent scope, role (condition, body, pipeline, substitution
   or supervised child), program and argument boundaries. Mark nonliteral
   words, redirects and uncertain working directories explicitly.
3. Evaluate each possible action, including branches that might not run.
   Preserve whole-input rules and the existing raw and joined checks.
   Keep the strongest decision across the complete input. A denial wins
   over a prompt, which wins over a pass. A read cannot approve its siblings.
4. Return one verdict through the existing adapter. A pass leaves control
   with the client. The parser never grants trust, rewrites input or starts
   a job. Keep the current mapping for hosts that cannot prompt.

A parser reports **complete**, **partial** or **unsupported** separately
from the policy verdict. Syntax recovery, missing tokens, an unknown
dialect, a dynamic executable and exhausted budgets prevent a claim of
complete coverage. Preserve findings from every trustworthy part. In the
experiment a parser failure leaves the original decision unchanged. Before
enforcement, specify how each client handles unresolved actions and
test the interaction with the existing internal-error policy. A parse
error alone cannot justify an approval.

### What to keep separate

- Inspect both the condition and body of a branch or loop. Keep case
  patterns separate from executable commands. A function definition does
  not prove a call occurred.
- Track directory changes only within their shell scope. A child process,
  subshell or background job cannot change the parent's directory. Carry
  uncertainty forward after branches with different possible directories.
- Keep quoted data and quoted here-documents inert. Inspect executable
  substitutions where the dialect permits expansion. Treat dynamic shell
  source as unresolved. Do not interpret it to find out what it would do.
- Validate the documented queue argument separator and inspect the child
  independently. A job reservation conveys no permission. Respect explicit
  tool selection. Parsing a test command must never install a language tool.

### Start with an offline comparison

Use only synthetic cases. Compare candidate facts with expected facts
and compare candidate decisions with the current guard in a disposable
repository. Keep raw text, paths and syntax trees in memory. Report fixture
IDs, stable reasons, counts and timings. Do not store or send commands.
Keep the comparison outside normal hooks until reviewed.

## Alternatives and first experiment

On macOS arm64 we compared 16 invented inputs using Bash 3.2.57 and
zsh 5.9 in syntax-only mode. These examples test specific constructs,
not general shell compatibility. Bash accepted rows 1–14 and rejected
15–16. zsh differed on row 6. Use the actual dialect when known. Record
an unknown dialect when the host does not identify it.

| Candidate | Observation | Next decision |
| --- | --- | --- |
| [brush-parser 0.5.0](https://docs.rs/brush-parser/0.5.0/brush_parser/) | Rust default options agreed with Bash on syntax acceptance for 16/16. We inspected both command names for rows 4 and 5. | Prototype a Rust visitor first. Prove nested word and here-document handling before selecting it. |
| [Tree-sitter Bash 0.25.1](https://github.com/tree-sitter/tree-sitter-bash) | With Python tree-sitter 0.27.0, rows 4 and 5 produced error trees. The other 14 matched the expected names or invalid status. | Keep as a comparison. Recovered trees need an explicit incomplete state. |
| [mvdan/sh v3.12.0](https://pkg.go.dev/mvdan.cc/sh/v3@v3.12.0/syntax) | Bash mode matched the names or invalid status in all 16 rows. | Keep as an independent test reference. A Go toolchain would complicate the single Rust binary. |
| Extend the current patterns | Small changes can cover individual spellings. They still need scope and quoting rules. | Retain the current guard as the baseline during evaluation. |

### Reproduce the comparison

Use the JSON strings in the [fixture file](0011-shell-cases.json) as
the source of truth. Rows 1–16 below are a display of the syntax probe.
JSON decoding restores newlines. Markdown also escapes vertical bars in
the table. Never copy escaped table text as shell input. The
expected column lists possible program names in source order, not an
execution trace. `?` marks an unresolved program. Use an empty temporary
home and no shell startup files. Never execute the samples.

| ID | Input | Expected |
| --- | --- | --- |
| 1 | `scan && pack` | `scan pack` |
| 2 | `scan \| sort` | `scan sort` |
| 3 | `if (probe); then build; fi` | `probe build` |
| 4 | `if (probe) then build; fi` | `probe build` |
| 5 | `while (ready) do assemble; done` | `ready assemble` |
| 6 | `if(check); then package; fi` | `check package` |
| 7 | `( (lint) ) > report` | `lint` |
| 8 | `echo 'test; pack'` | `echo` |
| 9 | `echo "$(inspect)"` | `echo inspect` |
| 10 | `cat <<'END'\nnotes\nEND\n` | `cat` |
| 11 | `cat <<END\n$(inspect)\nEND\n` | `cat inspect` |
| 12 | `case "$mode" in a) alpha;; b) beta;; esac` | `alpha beta` |
| 13 | `a=1 demo & finish` | `demo finish` |
| 14 | `"$runner" file` | `?` |
| 15 | `scan \|` | invalid |
| 16 | `if (check); then` | invalid |

- Pass each source as a single argument to Bash and zsh with `-n -c`.
  Compare exit status only. Do not use a shell to interpolate the source.
- In Rust call `Parser::new` with a byte cursor and `ParserOptions::default()`,
  then `parse_program()`. Record success or error. Inspect the condition
  and body separately on rows 4 and 5. Full extraction remains untested.
- For Tree-sitter reject a root with errors, including missing tokens.
  Walk named children in source order and read the name field of each
  command node. Count a single plain word as literal for these samples.
- In Go use `syntax.NewParser(syntax.Variant(syntax.LangBash))` and walk
  each parsed file. Read the first word of each nonempty call expression
  with `Lit()`. Treat an empty result as unresolved for this corpus.

### Expectations for the next experiment

The fixture file contains **expected** facts and verdicts, not measured
policy results. Each fact is an array of program name, start byte,
exclusive end byte, role and scope. Offsets refer to the program token in
the original UTF-8 input, including quotes for the unresolved name.
Scope labels are local to a row. `root` means the parent shell, `subN`
a nested shell at depth N, `pipeN` a pipeline stage, `jobN` a background
or supervised child and `fnN` a deferred function body. These are
analysis scopes, not predictions of process IDs or runtime behavior.

Use an artificial policy only in the offline runner. The program
`build` needs confirmation, `inspect` is denied and other literal
programs pass. Exclude uncalled definitions from this toy decision.
A dynamic executable or invalid syntax yields `unknown` in the
comparison report, never a fourth client decision. Invalid rows have
no expected complete facts. Retain any existing guard decisions.
Rows 17–22 extend the design with a continuation, both queue forms,
a directory change confined to a subshell, a function definition,
a conflicting decision and a multibyte character. They were not part
of the parser comparison.

## How we will measure it

1. Run these fixtures on Linux and macOS. Add table-driven cases for
   malformed input, nested scopes, separated parentheses, literal wrappers,
   conflicting decisions, escaped separators, redirects and Unicode byte
   ranges. Compare exact spans and roles, not just accepted syntax.
2. Require zero lost denials or prompts against the baseline. Pair each newly detected action
   with a data-only counterexample. Reject a candidate that classifies
   incomplete evidence as complete. Verify all four adapters against
   the same expected policy verdicts and record their distinct replies.
3. Bound input bytes, depth, nodes, analysis time and memory. Test each
   limit and one value beyond it. Include long malformed input and confirm
   cancellation without invoking an interpreter. Measure cold process
   p50, p95, peak memory and release binary size against the same build
   without the parser. Target the [existing guard budget](../TOOLING_RESEARCH.md)
   of 20 ms at p95. No performance conclusion follows from the syntax probe.
4. Check the supported Rust version, transitive dependencies, licensing
   and release targets. Require review before adding a dependency.
   Keep the former path available for rollback. A change to enforcement
   needs separate approval, a release and documentation in both languages.
