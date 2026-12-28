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

An explicit command. It adds no gate, hook, default or stored data.

```sh
ariki prove-fix --base origin/main --test tests/cart.py \
  --expect "assert 0 == 10" -- python3 -m pytest -q tests/cart.py
```

1. Resolve one merge base. Copy its committed files to a temporary directory,
   reusing the snapshot reader of progressive duplication. Do not run checkout
   hooks or Git filters.
2. **Control.** Run the command on that copy. A failure here means that the
   environment or the old suite is broken.
3. **Before.** Copy the files named by `--test` over it and run again. This run
   must fail.
4. **After.** Copy HEAD to a second directory and run again. This run must pass.
   Refuse uncommitted changes, as `ariki ci` does.

| Control | Before | After | Result |
| --- | --- | --- | --- |
| pass | fails with the `--expect` text | pass | `proven` |
| pass | fails, text absent or not given | pass | `unconfirmed`: read the failure |
| pass | pass | any | `not_proven`: the test does not detect the bug |
| pass | fail | fail | `not_fixed` |
| fail, timeout or missing tool | any | any | `unknown` |

Only `proven` exits 0. The expected text matters because a new test that calls
a function missing from the old code fails to compile. That is a failure, but
it does not reproduce a bug.

A test file that does not exist in the base makes the control fail when the
command names it. In that case run the control without the file and report it
as `not_run`. Whether `proven` may rest on a control that did not run is an
open question for this review.

### Limits

- The command runs project code, with the same trust as `checks.test`. Ariki
  never infers it or runs it from a hook.
- The copy has no ignored files, such as `node_modules` or a virtual
  environment. Those projects get `unknown` until we agree on a safe setup step.
- Tests inside the fixed source file cannot be copied without the fix.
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
