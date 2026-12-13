# Security policy

ariki runs inside every agent hook and every git hook, so a flaw in it can let an agent past a
gate or leak data into a model's context. We take reports seriously.

## Reporting

Report vulnerabilities **privately**: use GitHub's *Report a vulnerability* (Security tab of
`ariki-tools/ariki`) or write to **security@ariki.tools**. Please do not open a public issue.

Include what you found, how to reproduce it and the version (`ariki --version`). We acknowledge
within 3 working days, agree on a fix and a disclosure date with you, and credit you in the
release notes unless you prefer otherwise.

## In scope

- Guard bypasses: a command that skips a gate or a rule it should hit (`--no-verify` variants,
  hook redirection, force pushes, secret reads).
- A hook that fails closed when it should fail open, or traps an agent.
- Anything that sends data off the machine without configuration.
- Command injection through file names, branch names, payloads or configuration.

Supported versions: the latest release.
