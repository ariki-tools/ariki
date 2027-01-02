# 0008: Prove that a fix fixes something
- Status: proposed

## Motivation

An agent reports a bug fixed and adds a passing test. The test might also pass
on the broken code. A green run cannot tell those cases apart, and neither can
the health score. A reviewer should see that the test failed before the change
and passes after it.

[Kiro's bugfix specs](https://kiro.dev/docs/specs/bugfix-specs/) follow the
same order: reproduce the bug, fix it and preserve the remaining behavior.
Ariki can check the first two with the tests a project already has, without a
model or a prescribed workflow.

## Design

This proposed command would run only on explicit request. It adds no gate,
hook, default or stored data. The example assumes a runner that can identify
the selected test and assertion.

```sh
ariki prove-fix --base origin/main --test tests/cart.py \
  --expect "cart-total" -- python3 -m pytest -q tests/cart.py
```

1. Resolve one merge base. Copy its committed files to a temporary directory,
   reusing the snapshot reader of progressive duplication. Do not run checkout
   hooks or Git filters.
2. **Control.** Run the command on that copy. A failure here means that the
   environment or the old suite is broken.
3. **Before.** Make a fresh copy of the base. Apply only the test additions
   named by `--test` and run the command again. This run must fail.
4. **After.** Copy HEAD to a third directory and run again. This run must pass.
   Refuse uncommitted changes, as `ariki ci` does.

| Control | Before | After | Result |
| --- | --- | --- | --- |
| pass | fails the selected assertion | pass | `proven` |
| pass | fails without confirming the selected assertion | pass | `unconfirmed`: read the failure |
| pass | pass | any | `not_proven`: the test does not detect the bug |
| pass | fails the selected assertion | fails the same assertion | `not_fixed` |
| pass | fails | fails without confirming the same selected assertion in both runs | `unconfirmed` |
| fail, timeout or missing tool | any | any | `unknown` |

Before and After describe the new test. `unknown` takes precedence if any run
is incomplete or invalid or an original case fails, disappears or changes.

Only `proven` would exit 0. Identify the test and expected assertion before
running the experiment. A diagnostic can quote the expected text when a test
fails to compile. Treating a substring as proof would accept that build failure.

### Decision pilot

Run `cargo test --test prove_fix` to exercise the [decision table](../../tests/prove_fix.rs)
with synthetic observations. This is a test-only prototype. The installed CLI
does not run the experiment or accept reports.

The first trial covers a new test alongside at least one existing test. Use
the same selector in three fresh copies. Run the original suite on the base.
Add only the proposed test to another copy of the base. Run the suite on the
fixed revision. Require byte-identical additions before and after. Existing
tests, fixtures and test settings must match the control. A trusted runner
must establish these identities. Missing or changed inputs yield `unknown`.
Every original case must pass in all three runs. Match cases by
stable ID, independent of order. The new case must fail at the intended
assertion and then pass.

If the control cannot run, return `unknown`. Never infer success from skipped,
duplicate or missing cases, a different selection, inconsistent process status,
a build error or a timeout. If the runner cannot identify the failed assertion,
report `unconfirmed` for an otherwise valid failure followed by a pass.

The pilot assumes a trusted runner can distinguish assertion failures from
infrastructure errors. It does not parse logs or authenticate reports. Measure
runner support before choosing a public interface. Keep execution explicit and
independent of hooks and merge decisions.

### Limits

- The command runs project code, with the same trust as `checks.test`. Ariki
  never infers it or runs it from a hook.
- The copy has no ignored files, such as `node_modules` or a virtual
  environment. Those projects get `unknown` until we agree on a safe setup step.
- Tests inside the fixed source file cannot be copied without the fix.
- A flaky test can mimic a fix. Repeat the experiment when results vary.
- One failing example is not proof of correctness. The project suite still has
  to cover the behavior that must not change.
- Report commit IDs, outcomes and durations. Leave commands and output out of
  JSON and telemetry. Cap any output returned to a model with `util::cap`.

### Manual trial

We ran the *before* step by hand on the change that adds the warning about a
missing test command. The new end-to-end test failed on the old code at its own
assertion and passed on the new code. The unit tests of the same change could
not be used: their module does not exist in the old code. The before run took
21 seconds, nearly all of it compilation in a separate target directory.

### Path quoting regression replay

In a separate manual run, we compared the parent of the [path quoting fix](https://github.com/ariki-tools/ariki/commit/af8ddbb2ac28e85e4c0d3b9d9da5a74a97f62c95)
with the fix. The original five tests passed. Adding only the new regression
test exposed exit 0 instead of 2 for an unquoted path with invalid UTF-8.
Applying the two-line Git change made all six tests pass. We compared the
resulting source tree with the fixed revision byte for byte. This replay
illustrates the method without a machine-verified assertion ID. The five neighboring
cases stayed green. The three test runs took 3.26, 3.23 and 3.63 seconds on one
machine, excluding compilation. This is one project and one runner. It does
not establish cross-language accuracy or a general time budget.

## Alternatives

- **Ask the agent for evidence.** Useful in a review, but the agent writes it.
- **Mutation testing.** It measures how much a suite detects, at a higher cost.
  It answers a different question and can follow this one.
- **Generate property tests.** This needs a model or a specification. Ariki can
  run such tests when a project has them.
- **Require it on every `fix:` commit.** Configuration and documentation fixes
  have no failing test. Consider a gate only after measuring the command.

## How we will measure it

Use synthetic repositories with a real fix, a test that always passes, a test
that fails to compile on the old code, a broken environment, a timeout and a
failed fix. Accept no false `proven`. Then replay past fixes from at least three
projects and record the share that ends as `unknown`, and the added time. Drop
the proposal if most real fixes cannot be evaluated.
