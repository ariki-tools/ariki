---
title: Install & tools
description: Install Ariki on macOS or Linux and see which linters, security scanners, and code-health tools it coordinates.
---

Ariki is a single binary. It needs **git 2.54+** (for named hooks) and **kimün 0.53+** (`km`) for code-health analysis; every other tool is optional.

## Install

### Homebrew (recommended)

```bash
brew install ariki-tools/tap/ariki     # macOS and Linux; brings git and kimün too
```

### Installer script

Download the installer, inspect it, and run it. It selects the binary for your machine, verifies its SHA-256 checksum, and installs into `~/.local/bin`:

```bash
curl -fsSLO https://ariki.tools/install.sh
less install.sh
sh install.sh
```

### From source

```bash
cargo install --git https://github.com/ariki-tools/ariki
```

### Install tools for your repository

Let Ariki preview or install the tools it can use for the languages in your checkout. It uses Homebrew or cargo, never `sudo`, and only prints a plan without `--yes`:

```bash
ariki setup          # preview the plan
ariki setup --yes    # install recommended tools
ariki doctor         # check installed versions and wiring
```

## Automatic updates with Homebrew

Ariki leaves automatic updates off by default. To keep Ariki and Kimün current on your machine, run `ariki updates daily`. At the first agent session start after 24 hours, Ariki asks Homebrew for updates in the background. The first session after setup can run immediately. Sessions share a lock and the last attempt, including failed attempts. A session that starts in a repository where the Git hook review reports a warning does not schedule updates; see [Review Git hooks before installation](/docs/troubleshooting/#review-git-hooks-before-installation).

```bash
ariki updates                              # show preferences and last result
ariki updates daily                        # Ariki and Kimün
ariki updates session --tools ariki,kimun,gitleaks,ast-grep,just
ariki updates off                          # stop scheduling new upgrades
```

Choose only tools already installed through Homebrew. Each command with a mode replaces the selection. Homebrew may also upgrade dependencies. Check `ariki doctor` and `which -a ariki km` if a shell still uses an older copy. The next call through a Homebrew link uses the upgraded binary. Running processes keep their current version.

Settings live in `~/.config/ariki/updates.toml` and apply across projects. Session mode checks at each start event, including a resume if the client sends another start. Daily mode needs a session to trigger it. With Git alone, use your package manager manually. This release supports the standard Homebrew locations on macOS and Linux.

## Projects with an existing Git hook manager

Use `ariki init --no-git-hooks` to configure agent hooks and project files while leaving Git hooks untouched. It keeps any previously registered Ariki hooks too. Inspect `git hook list pre-commit` and choose one place to run the stage check. Without `--no-git-hooks`, `ariki init` stops with an error while `ariki doctor --hooks` reports a Git hook warning.

`ariki setup --yes` now verifies Git and Kimün before discovering language tools. Review the plan with `ariki setup`. If Homebrew requires trust, review the formula before granting access. Ariki never grants tap trust automatically.

### How Ariki chooses tools

Run `ariki setup` in a trusted repository to see the plan. Ariki looks at tracked files and new files Git does not ignore. It skips symbolic links and dependency directories such as `node_modules`, `vendor`, `.venv` and `target`. Git and Kimün remain prerequisites. Security checks stay in place.

- An agent configuration file does not require a JavaScript environment. For JSON or JSONC, Ariki recommends Biome only when the project configures it.
- YAML suggests Actionlint only for files directly inside `.github/workflows/`. For example, switching the macOS runner in `.github/workflows/ci.yml` keeps the same Actionlint recommendation. Ariki uses the file path to make that choice.
- An incomplete plan returns a nonzero exit code. With `--yes`, setup can install tools for unaffected directories before reporting the error.
- For TypeScript in a package with ESLint, restore that package’s dependencies. If mise pins Ruff, install the project version.

This selection covers installation recommendations. Quality gates still use their existing settings. If the inventory or a required configuration file cannot be read, fix it and review the plan again.

## Tools

Ariki does not analyze code itself. It decides when each tool runs, on what scope, and what feedback returns to you or your agent. Only installed tools run; missing optional tools are skipped with a note.

| Tool | Used for | Tiers | `ariki setup` |
|---|---|---|---|
| [git](https://git-scm.com) 2.54+ | Named hooks alongside any hook manager (older git uses classic hook files) | stage, push | required |
| [kimün](https://kimun.tools) 0.53+ (`km`) | Code-health score, cognitive complexity, duplication, infra smells, dead doc links, agent context budget, impact, and repo language detection | edit, stage, push, review | required |
| [gitleaks](https://github.com/gitleaks/gitleaks) | Secrets in staged changes and agent edits | change, stage | recommended |
| [ast-grep](https://ast-grep.github.io) | Agent mistakes linters miss (focused/skipped tests, empty catch/pass, debugger calls, `todo!()` stubs) on added lines, project `sgconfig.yml` rules, and code-graph caller lookup | edit, change, stage, review | recommended |
| [golangci-lint](https://golangci-lint.run), [squawk](https://squawkhq.com), [zizmor](https://docs.zizmor.sh), [typos](https://github.com/crate-ci/typos), [buf](https://buf.build) | Stack profiles: Go packages, Postgres migrations, workflow security, spelling, Protobuf (`buf lint` on added lines), when configured or pinned in mise | edit, stage | from your project |
| [shfmt](https://github.com/mvdan/sh) | Shell formatting when configured in `.editorconfig` or pinned in mise | edit, stage | from your project |
| [opengrep](https://opengrep.dev), [trivy](https://trivy.dev) | Security at push on changed files: opengrep (`.opengrep.yml`/`.semgrep.yml`, new findings only), trivy for Dockerfiles, IaC, and lockfiles (high/critical; compromised 0.69.4–0.69.6 refused) | push, ci | from your project |
| [osv-scanner](https://google.github.io/osv-scanner/), [cargo-deny](https://embarkstudios.github.io/cargo-deny/) | Dependency checks when lockfiles change: osv-scanner (new vulnerabilities vs base), cargo-deny (advisories, bans, licenses, sources per touched workspace) | push, ci | from your project |
| [ruff](https://docs.astral.sh/ruff/) | Python lint and format | edit, stage | if Python |
| [biome](https://biomejs.dev) | JS, TS, JSON, CSS (unless eslint/prettier is configured) | edit, stage | if JS/TS |
| [shellcheck](https://www.shellcheck.net), [rubocop](https://rubocop.org), [hadolint](https://github.com/hadolint/hadolint), [actionlint](https://github.com/rhysd/actionlint) | Shell, Ruby, Dockerfiles, GitHub Actions workflows | edit, stage | if present |
| rustfmt, gofmt, dart format | Rust, Go, Dart formatting | edit, stage | toolchain |
| eslint, prettier, black | Your project’s own JS/TS or Python style when configured | edit, stage | from your project |
| [just](https://just.systems) | Project tasks (`just lint`, `just test`, `just ci`) | push, ci | recommended |
| [gh](https://cli.github.com) | GitHub commit status for `ariki ci --signoff` | ci | yours |
| claude, codex, agy, cursor-agent | Wired coding agents and headless reviewers | all, review | yours |
