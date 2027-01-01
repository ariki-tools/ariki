# When formatting reveals a duplicate

An existing exception handler can start matching another file after a linter removes an outer block, spells out the default exception class and renames the local exception variable. A new match is real evidence of shared structure. Its first appearance in a report does not tell us when the operations were written.

## Reproduce locally

Run `ruby tests/test_clone_provenance.rb` from the repository root. This optional research test uses Ruby 3.4, Prism 1.9, Minitest and Kimün 0.54.0 or 0.55.0. It does not install a language profile, execute the analyzed code or change any gate.

The fixture keeps a peer with a different operation in a temporary directory. Kimün reports zero groups before the rewrite and one afterwards. The normalized method retains its original operations. A separate test copies the method to a second owner while keeping the original. That copy has no predecessor at its destination.

## How to interpret the probe

1. Start with the same tracked path at the unique merge base and at the candidate. The caller supplies both source strings and the added line numbers inside one detector location. Never search unrelated files for a convenient predecessor.
2. Locate a single instance method in the same lexical class or module chain. Check the parameters, protected statements and handler. Restrict normalization to a sole rescue, an optional outer begin, implicit or explicit StandardError and a renamed local binding in a simple handler.
3. Treat `same_method_shape` as a review clue. Check every added line in the overlap. A detector can include unchanged visibility declarations beyond a method. A supplied line outside the method produces `unresolved`. On the method’s first and last lines, the probe also rejects any non-whitespace text outside the definition, including a visibility declaration or a trailing comment.
4. Keep the existing gate decision in every case. A different call, another owner, an ambiguous definition, a changed exception type or an unsupported handler needs review. Absolute growth, the ratio target and independent scanner budgets still apply.

## Read an observation

The [offline probe](../tests/clone_provenance.rb) pairs methods. The [observation](../tests/clone_observation.rb) returns an ordered list of fixed symbols from `CloneProvenance.observe(before, after, added_lines)`. The first symbol is the existing classification. Further symbols describe the comparison. No source or identifiers appear in that list.

| Observation | What to review |
| --- | --- |
| `same_method_shape, outer_begin, local_rename, exception_lookup_unknown` | The outer block covered the entire method and the handler renamed its local. Check the exception class manually. Explicit `StandardError` can resolve to a shadowed constant. |
| `same_method_shape, context_changed` | Review edits outside the method. Removing a visibility declaration or redefining a constant can change behavior even when both handlers name `StandardError`. |
| `unresolved, unpaired_handler` | An identical normalized handler lacks a unique predecessor at its destination. Check for a new copy even when the queried method itself has a predecessor. |
| `unresolved` | The input is incomplete, ambiguous, changed or unsupported. Review the original match. |

For a matched method, the probe compares the bytes before its definition and the bytes after its end separately. It appends `context_changed` if either differs. This includes whitespace, comments and unrelated edits in the same file. The flag cannot tell which edit matters. An unchanged context cannot establish visibility, constant resolution or runtime equivalence. Changes in other files remain invisible.

The [synthetic cases](../tests/test_clone_provenance.rb) compare both directions of a rewrite. They keep a pre-existing peer with different protected operations, then copy its handler into a third owner. Removing the peer while adding the copy still leaves the new owner unpaired. Every supplied line must belong to the same unique method. A line shared by two methods, a partial `begin`, a change from module to class or a class or module body with its own `rescue` or `ensure` requires review.

The extra-copy check covers supported instance methods within the supplied file pair. If either file contains a method definition outside the index, the entire pair returns `unresolved`. This includes singleton methods, `private def` and definitions inside conditionals, even when unrelated to the queried method. This conservative choice prevents a hidden copy or shared line from receiving a match. The probe cannot see copies in other files, methods created at runtime or unsupported handler shapes. Check every detector location separately. An unchanged shape never proves that a new duplicate is safe.

## Limits and next step

Matching syntax cannot establish runtime equivalence. Constant shadowing, reflection, dynamic dispatch, source directives and changes elsewhere can affect behavior. The probe cannot verify file identity, repository history or the completeness of a caller's diff. Never accept its output as authorization.

Keep language parsing in optional analyzers. A future language-neutral diagnostic should carry the baseline, path, owner, changed ranges, analyzer version and reason for uncertainty. Validate these against trusted snapshots and measure false matches on several languages before considering any policy change. Keep raw source local.
