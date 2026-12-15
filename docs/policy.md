# Required checks for teams

Start with `ariki guide` for individual work. Use a policy when several projects need the same mandatory checks. The policy command works without agent integrations, account setup or a project configuration.

## Provision a policy

Keep the policy, programs and self-contained rules on a trusted read-only volume outside the checkout. Use absolute paths without parent traversal. Compute each lowercase SHA-256 with `shasum -a 256 FILE` on a trusted copy and replace the placeholders. Keep only the checks you need.

```toml
schema = 1

[[checks]]
id = "history"
provider = "gitleaks"
executable = "/opt/checks/gitleaks"
sha256 = "<binary digest>"
rules = "/opt/checks/gitleaks.toml"
rules_sha256 = "<rules digest>"
timeout_seconds = 60

[[checks]]
id = "maintainability"
provider = "external"
executable = "/opt/checks/maintainability"
sha256 = "<adapter digest>"
timeout_seconds = 90
```

Use 1–32 unique IDs of up to 64 ASCII letters, digits, dots, hyphens or underscores. Every check is mandatory. The file limit is 64 KiB. Each process gets 1–600 seconds. The file digest covers the exact bytes, including whitespace.

## Inspect and run

```sh
ariki policy --file /opt/checks/team.toml --explain --json
ariki policy --file /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256" --json
ariki ci --policy /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256"
```

Choose one enforcement command. Explanation checks paths, file hashes and executable permission bits without running providers. A ready result only describes those checks. Execution needs a clean checkout with complete history and commits in BASE..HEAD. It records both resolved commits. A blocking finding or a technical failure exits nonzero. Reports omit scanner output. The policy-only command ignores project settings. Combined CI always evaluates the policy before running the usual project checks fresh. Existing project scans may overlap.

In protected CI, pin the Ariki build, job definition, base, expected HEAD and policy digest independently of the submitted branch. Verify the checkout matches that HEAD. Choose an isolated disposable runner with trusted Git configuration, no credentials, a controlled temporary directory and no concurrent writers. Use the standalone policy command for untrusted submissions. Combined CI also runs project-defined commands. Local success cannot attest a protected job.

## Provider contract

Providers run in the repository root with closed standard input. They inherit only a system search path (/usr/bin:/bin), TMPDIR and Git settings disabling replacement objects and terminal prompts. Provision interpreters, dependencies and any transitive rules separately. Ariki checks files before launch. It does not sandbox the tool or prevent a writer from replacing files after verification.

- Gitleaks uses git mode over the resolved commit range with the pinned configuration. Inline allow comments and the checkout ignore file are disabled. Exit 10 signals findings. Unexpected diagnostics on stderr or other nonzero exits block approval. Coverage depends on the pinned scanner, rules and Git diff semantics.
- An external program receives `--base SHA --head SHA`. Read the exact commits, run the chosen analyzer, and write a single JSON object up to 4096 bytes on stdout. Return `{"status":"pass"}` with exit 0 or `{"status":"findings"}` with exit 1. Any other combination is an error. Keep the adapter and all invoked tools outside project control. Use absolute tool paths. Never evaluate project text as shell input.

Policy checks currently apply to explicit command invocations. Staged files, automatic agent events, path selectors and review approvals are outside this version.
