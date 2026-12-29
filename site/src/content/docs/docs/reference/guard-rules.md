---
title: Guard rules
description: Shell commands denied or gated for human confirmation before an agent runs them.
---

Ariki only checks commands the client forwards. If a command is blocked, look for the code in brackets. For example, `guard.extra-deny` means the operation matches a restriction under `[guard].extra_deny` in `.ariki.toml`. Stop and check the approved workflow with the project owner.

| Rule | Decision | Catches |
|---|---|---|
| `guard.no-verify` | **deny** | `--no-verify`, `git commit -n` |
| `guard.hooks-tamper` | **deny** | `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `SKIP_HOOKS` |
| `guard.command-approval` | **deny** | `ariki` with `--approve-commands` or `--forget-commands`, and paths naming the approval directory next to a `/`. A bare directory name without a slash is not matched |
| `guard.force-push` | **deny** | `push --force`, `-f`, `+branch` without `--force-with-lease` |
| `guard.force-push-protected` | **deny** | Any force push to `guard.protected_branches` |
| `guard.pipe-to-shell` | **deny** | `curl … \| sh` and similar remote-script pipes |
| `guard.rm-root` | **deny** | Recursive `rm` of `/`, `~`, `.`, `..`, `.git`, `*` |
| `guard.system` | **deny** | `chmod 777`, `mkfs`, `dd of=/dev/…` |
| `guard.discard-work` | **ask** | `reset --hard`, `clean -f`, `checkout -- .`, `stash drop` |
| `guard.sudo` | **ask** | `sudo`, `doas` |
| `guard.secret-read` | **ask** | Reading `.env` (not `.env.example`), private keys, cloud and registry credentials |
| `guard.push-protected` | **ask** | Pushing straight to `main` (when `block_push_to_protected` is set) |
| `guard.extra-deny` | **deny** | Your custom regex patterns in `guard.extra_deny` |

## Reading a decision

```sh
ariki explain guard.extra-deny
ariki explain guard.sudo --json
ariki guard --json "git status"
```

`explain` reads the built-in catalog. It exits 0 for known rules even if disabled. `guard` uses current settings without executing the command. It exits 0 for `allow` and 1 for `ask` or `deny`. An error without a valid decision leaves the result unverified.

In JSON schema 1, use `decision`, `code` and `next_action` for automation. Read `reason` and `guidance` for context. `source` distinguishes `builtin` from `project`. An allowed command has null code, action, reason, guidance and source. `retryable` is false because repeating the same request cannot change policy. The display `message` numbers matching project entries from 1 in configuration order, hiding the pattern. `requires_human` flags confirmation or a handoff to a person. Only `ask` requests confirmation. A denial stays blocked. On Codex, Ariki also blocks confirmation requests and explains why. Cursor receives separate human and agent messages.

:::note[Not a sandbox]
Ariki guards the quality process; pair it with your agent’s sandbox and a dedicated security layer for untrusted code execution.
:::
