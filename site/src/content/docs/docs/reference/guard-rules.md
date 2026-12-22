---
title: Guard rules
description: Shell commands denied or gated for human confirmation before an agent runs them.
---

Before any shell command an agent runs (~15 ms), Ariki checks it against these rules. Test any command with `ariki guard "…"`.

| Rule | Decision | Catches |
|---|---|---|
| `guard.no-verify` | **deny** | `--no-verify`, `git commit -n` |
| `guard.hooks-tamper` | **deny** | `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `SKIP_HOOKS` |
| `guard.command-approval` | **deny** | Agent requests to change Git command approvals and direct references to the approval directory |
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

:::note[Not a sandbox]
Ariki guards the quality process; pair it with your agent’s sandbox and a dedicated security layer for untrusted code execution.
:::
