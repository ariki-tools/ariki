# 0002 Reusable policies and required checks
- Status: proposed

## Motivation

A team wants contributors to run the same checks from a terminal, an agent session and CI. Today an organization can configure thresholds and add CI steps, but cannot express a reusable requirement such as “run a specific scanner against the staged content and require an independent review when these paths change”. An installed alternative scanner may have different semantics. A missing tool, a skipped check and a clean scan need distinct outcomes.

The goal is to let teams share versioned policy as data while keeping a single-project setup simple. Existing projects without a policy keep their defaults. No account, central service, AI client or new runtime is required.

## Design

### First increment

Keep the first use independent of policy. A person can run `ariki guide` before installing hooks to learn what to check next. Agent sessions should start with a baseline so a first-time user receives feedback on their own changes. The baseline hook only records file hashes. It does not start a sync. Omit raw commands and Git diagnostics from new telemetry rows by default. Existing local databases are not rewritten.

A project that opts into `[checks] required_sast = "semgrep"` or `"opengrep"` gets a scan of the clean project with that tool and its matching committed rules file. This is a repository preference, subject to tool exclusions. Neither a cached pass nor an alternative tool satisfies it. An installation without ariki cannot enforce it locally. This increment does not implement centrally managed policy.

### Initial policy scope

Start with explicit committed ranges in a clean checkout with full history. Let the operator select an external policy file and pin its SHA-256 digest. Require every listed check to pass. Verify executable and rule digests before launch. Support Gitleaks and a small JSON protocol for external executables. Provide a read-only explanation and machine-readable results without scanner output. Keep the policy command independent of project configuration and run required checks before project commands in combined CI.

This design assumes immutable trusted tools and an isolated runner. The operator controls the job definition, checkout and comparison base. A digest alone cannot sandbox a program or protect its dependencies. Extend this scope to the selectors and approval model below after gathering feedback.

### Proposed organization layer

Build on the project setting. Support one trusted, locally available policy file selected outside the working tree. The team provisions it through its existing distribution mechanism. CI independently pins the policy and checker versions. A repository can add checks or request stricter settings. Reject conflicts instead of silently overriding required controls.

Illustrative syntax for the trusted file, not accepted by current releases.

```toml
schema = 1

[[checks]]
id = "source-security"
provider = "semgrep"
events = ["push", "ci"]
scope = "changed"
required = true
rules = "rules/security.yml"
```

Resolve rule paths relative to the trusted policy bundle. Bind the policy digest to the rules and provider version constraints. Do not load executable definitions from an untrusted branch. A required named provider cannot silently fall back to a different engine. If a provider has no way to inspect the requested snapshot, report an error. Keep automatic detection for projects that have not opted in.

Separate the check result from the action taken by each host. Use pass, findings, error and not_applicable. Only the policy selector can determine that a check does not apply. Missing binaries, timeouts, unsupported snapshots and malformed results are errors. A required check with an error or blocking findings fails at its declared enforcement event. An advisory event can return feedback and stop retrying without granting a pass at a later event.

Give the terminal, agent adapters and CI the same result. Include a stable check ID, policy digest, provider identity and version, scope, base and target identities, status, reason code and elapsed time. For a staged check use the index tree, for a push use the relevant outgoing refs, and for CI use the explicit comparison range. Never reuse a successful result across different inputs. Use bounded diagnostics locally. Keep command lines, patches, raw tool output and source snippets out of persisted telemetry by default.

Provide a read-only way to explain the effective policy for an event, including where each requirement came from, why it applies and whether the provider is available. Distinguish an installed adapter from a live event witnessed by an integration test. CI verifies protected requirements from its own trusted input. A local report is diagnostic evidence only.

### Follow-up extensions

1. Expose the same contract to external checkers. Resolve a logical provider ID through a trusted registry with fixed argument arrays, time limits and supported scopes. Do not interpolate repository data into shell commands. Accept structured findings such as SARIF through adapters. Keep enforcement and selection inside ariki.
2. Add policy selectors for changed paths and required reviewer roles. Agents may suggest reviewers. Only the hosting provider can attest an actual approval for a given revision.
3. Allow independently selected agent, Git and CI integrations. Detect overlapping registrations and preserve unrelated hooks. Use a single check owner per event.
4. Add a second organization fixture with different rules to ensure the implementation has no industry, language or hosting-provider assumptions.

## Alternatives

- Extra CI commands are useful for arbitrary tests but do not explain whether a required provider evaluated the intended inputs.
- A full policy language can express complex decisions. Start with a small declarative schema and allow external engines to evaluate structured facts when needed.
- A separate company CLI can wrap every invocation but duplicates installation, event handling and reporting.

## How we will measure it

Use synthetic repositories and a fake provider. Verify clean results, findings, unavailable tools, incompatible versions, timeout, invalid output, irrelevant paths, missing comparison base, changed policy and an attempted downgrade. Require identical verdicts for identical inputs across terminal and CI. Verify existing configurations retain their behavior. Verify missing required tools never report success and no synthetic sensitive marker reaches persistent logs.

Measure cold and warm latency against the same repository without an organization policy. Verify one invocation per check and snapshot within an event. As staged checks are added, test both directions of disagreement between the index and working tree. As agent adapters are added, exercise the first turn, resume, bounded retries and concurrent worktrees.
