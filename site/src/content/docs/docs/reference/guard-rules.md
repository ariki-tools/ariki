---
title: Guard rules
description: Shell commands denied or gated for human confirmation before an agent runs them.
---

Ariki only checks commands the client forwards. If a command is blocked, look for the code in brackets. For example, `guard.extra-deny` means the operation matches a restriction under `[guard].extra_deny` in `.ariki.toml`. Stop and check the approved workflow with the project owner.

The table describes individual rules and common matches. Options, command prefixes and rule order can change the result. Within the destructive command group, the first enabled match wins. A confirmation request can take precedence over a later denial. Check the complete command with `ariki guard`.

| Rule | Decision | Catches |
|---|---|---|
| `guard.no-verify` | **deny** | `--no-verify` on a `git` command, `git commit -n` |
| `guard.hooks-tamper` | **deny** | `core.hooksPath`, `HUSKY=0`, `LEFTHOOK=0`, `SKIP_HOOKS`, `ARIKI_SKIP`. Exact read-only `git config --get core.hooksPath` queries are allowed |
| `guard.command-approval` | **deny** | `ariki` with `--approve-commands` or `--forget-commands`, and paths naming the approval directory next to a `/`. A bare directory name without a slash is not matched |
| `guard.force-push` | **deny** | `push --force`, `-f`, `+branch` without `--force-with-lease` or `--force-if-includes` |
| `guard.force-push-protected` | **deny** | A force push when Ariki recognizes a protected branch, including with lease. The general `guard.force-push` rule can match first. |
| `guard.pipe-to-shell` | **deny** | `curl … \| sh` and similar remote-script pipes |
| `guard.rm-root` | **deny** | Recursive `rm` of `/`, `~`, `$HOME`, `.`, `..`, `.git`, `*` |
| `guard.system` | **deny** | `chmod 777`, `mkfs.<type>`, `dd if=… of=/dev/…` |
| `guard.discard-work` | **ask** | `reset --hard`, `clean -f`, `checkout -- .`, `restore .`, `stash drop`, `stash clear`, with the matching argument order when the subcommand directly follows `git` |
| `guard.sudo` | **ask** | `sudo`, `doas` |
| `guard.secret-read` | **ask** | `.env` (not `.env.example`), private keys, cloud and registry credentials passed to common readers such as `cat`, `head`, `grep`, `cp` or `curl`. Detection depends on the reader and argument syntax |
| `guard.push-protected` | **ask** | A push when Ariki recognizes a protected branch and `block_push_to_protected` is enabled. |
| `guard.extra-deny` | **deny** | Your custom regex patterns in `guard.extra_deny`. A pattern that is not a valid regex is skipped |

**Enforce branch protection on the Git server too.** Ariki compares parts of the arguments with `guard.protected_branches`. It can miss implicit destinations, branch names containing slashes and some refspec forms. A local result cannot guarantee a safe destination.

Each of these rules depends on a setting in `[guard]`.

| Setting | Rules |
|---|---|
| `block_no_verify` | `guard.no-verify`, `guard.hooks-tamper` |
| `block_force_push` | `guard.force-push` |
| `block_push_to_protected` | `guard.push-protected` |
| `ask_destructive` | `guard.discard-work`, `guard.sudo` |
| `ask_secrets` | `guard.secret-read` |

## Reading a decision

```sh
ariki explain guard.extra-deny
ariki explain guard.sudo --json
ariki guard --json "git status"
```

`explain` reads the built-in catalog. It exits 0 for known rules even if disabled. `guard` uses current settings without executing the command. It exits 0 for `allow` and 1 for `ask` or `deny`. An error without a valid decision leaves the result unverified.

In JSON schema 1, use `decision`, `code` and `next_action` for automation. Read `reason` and `guidance` for context. `source` distinguishes `builtin` from `project`. An allowed command has null code, action, message, reason, guidance and source. `retryable` is false because repeating the same request cannot change policy. A project pattern that matches the command line is reported ahead of built-in rules. The display `message` gives the position of the first matching project entry, counting from 1 in configuration order, and hides the pattern. `requires_human` flags confirmation or a handoff to a person. Only `ask` requests confirmation. A denial stays blocked. On Codex, Ariki also blocks confirmation requests and explains why. Cursor receives separate human and agent messages.

If `ariki guard` cannot load the configuration, it writes a brief error to stderr without repeating source lines or rejected values. An empty stdout means there is no decision. Stop and check the permissions, syntax and settings in `.ariki.toml`.

Client hooks behave differently. If they cannot load the configuration, they warn on stderr and use built-in defaults. Project rules such as `extra_deny` will be missing. Fix the configuration before continuing.

:::note[Not a sandbox]
Ariki guards the quality process; pair it with your agent’s sandbox and a dedicated security layer for untrusted code execution.
:::
