# When formatting reveals a duplicate

An existing exception handler can start matching another file after a linter removes an outer block, spells out the default exception class and renames the local exception variable. A new match is real evidence of shared structure. Its first appearance in a report does not tell us when the operations were written.

## Reproduce locally

Run `ruby tests/test_clone_provenance.rb` from the repository root. This optional research test uses Ruby 3.4, Prism 1.9, Minitest and Kimün 0.54.0. It does not install a language profile, execute the analyzed code or change any gate.

The fixture keeps a peer with a different operation in a temporary directory. Kimün reports zero groups before the rewrite and one afterwards. The normalized method retains its original operations. A separate test copies the method to a second owner while keeping the original. That copy has no predecessor at its destination.

## How to interpret the probe

1. Start with the same tracked path at the unique merge base and at the candidate. The caller supplies both source strings and the added line numbers inside one detector location. Never search unrelated files for a convenient predecessor.
2. Locate a single instance method in the same lexical class or module chain. Check the parameters, protected statements and handler. Restrict normalization to a sole rescue, an optional outer begin, implicit or explicit StandardError and a renamed local binding in a simple handler.
3. Treat `same_method_shape` as a review clue. Check every added line in the overlap. A detector can include unchanged visibility declarations beyond a method. Including a changed declaration in the input produces `unresolved`.
4. Keep the gate blocking in both cases. A different call, another owner, an ambiguous definition, a changed exception type or an unsupported handler needs review. Absolute growth, the ratio target and independent scanner budgets still apply.

## Limits and next step

Matching syntax cannot establish runtime equivalence. Constant shadowing, reflection, dynamic dispatch, source directives and changes elsewhere can affect behavior. The probe cannot verify file identity, repository history or the completeness of a caller's diff. Never accept its output as authorization.

Keep language parsing in optional analyzers. A future language-neutral diagnostic should carry the baseline, path, owner, changed ranges, analyzer version and reason for uncertainty. Validate these against trusted snapshots and measure false matches on several languages before considering any policy change. Keep raw source local.
