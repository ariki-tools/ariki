---
title: Team policies
description: Enforce pinned mandatory checks across repositories with ariki policy and ariki ci --policy.
---

Individual projects can skip policy setup and start with `ariki guide`. Use a policy when multiple repositories must pass the same mandatory checks without relying on project configuration or agent accounts.

## 1. Provision a policy

Store the policy file, provider binaries, and rules on a trusted read-only volume outside the repository checkout. Use absolute paths and compute lowercase SHA-256 digests with `shasum -a 256 FILE`:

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

Policies allow 1–32 unique check IDs (up to 64 ASCII letters, digits, dots, hyphens, or underscores), a 64 KiB file limit, and 1–600 second timeouts.

## 2. Inspect and run

```bash
ariki policy --file /opt/checks/team.toml --explain --json
ariki policy --file /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256" --json
ariki ci --policy /opt/checks/team.toml --base "$BASE_SHA" --policy-sha256 "$POLICY_SHA256"
```

- `--explain` verifies paths, digests, and executable bits without running providers.
- Execution requires a clean checkout with complete history in `BASE..HEAD`.
- `ariki policy` ignores project settings — use it in protected CI for untrusted submissions.
- `ariki ci --policy` evaluates the policy first, then runs project checks fresh.

## Provider contract

Providers run in the repository root with closed stdin and a minimal environment (`/usr/bin:/bin`, `TMPDIR`, safe Git flags).

- **`gitleaks`:** Runs in git mode over `BASE..HEAD` with pinned rules and checkout ignores disabled. Exit `10` signals findings.
- **`external`:** Receives `--base SHA --head SHA` and writes one JSON object (≤ 4096 bytes) on stdout: `{"status":"pass"}` (exit `0`) or `{"status":"findings"}` (exit `1`).

For full operational security notes, see [`docs/policy.md`](https://github.com/ariki-tools/ariki/blob/main/docs/policy.md).
