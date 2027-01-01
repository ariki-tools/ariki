---
title: Install & tools
description: Install Ariki on macOS or Linux, preview the tools your project needs and verify which checks ran.
---

Choose one installation method. Homebrew includes Git and Kimün. If you use the script or Cargo, check those two prerequisites separately.

## Install

### Homebrew (recommended)

```bash
brew install ariki-tools/tap/ariki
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

## Tools

[Requirements](#what-do-i-need) · [By language](#how-ariki-chooses-tools) · [Install tools](#install-tools-for-your-repository) · [Verify checks](#which-checks-actually-ran)

**Start with a preview.** In a Git project you trust, run this command to see what Ariki found and what it would install. It installs nothing.

```bash
ariki setup
```

For example, in a Python project with Homebrew, you might see this line if Ruff is missing.

`→ brew install ruff` — Ruff checks and formats Python code.

- **✓ Found** — Ariki detected the command.
- **→ Proposed** — review the package and the install command.
- **✗ Needs attention** — check the version and your `PATH` or install manually.
- **⚠ Notice** — read the reason. If the plan is incomplete, fix the inventory or project settings and preview again.

### What do I need?

**Required for setup** · [Git](https://git-scm.com) 2.54+ supports named hooks. [Kimün](https://kimun.tools) 0.53+ (`km`) measures maintainability, complexity and duplication. Older Git versions have limited support for classic hooks.

**Recommended for every project**

- [Gitleaks](https://github.com/gitleaks/gitleaks) looks for exposed secrets in agent edits, staged changes and commits in CI.
- [ast-grep](https://ast-grep.github.io) spots patterns such as skipped tests on added lines, runs project rules and helps find callers.
- [just](https://just.systems) runs project tasks. Ariki can pick up `just lint` and `just test`.

### How Ariki chooses tools

Ariki looks at tracked files and new files Git does not ignore. It skips symbolic links and directories such as `node_modules`, `vendor`, `.venv` and `target`. In a monorepo, check each package’s settings and versions pinned with mise.

<details class="tool-group"><summary>Python · Ruff and Black</summary>

For `.py` files, setup can recommend [Ruff](https://docs.astral.sh/ruff/) for linting and formatting. If you configure [Black](https://black.readthedocs.io/) in `[tool.black]`, setup can offer Black for formatting and Ruff for linting. Respect any pinned Ruff version.

</details>

<details class="tool-group"><summary>JavaScript, TypeScript, CSS and JSON · Biome, ESLint, Prettier</summary>

JavaScript, TypeScript or CSS can prompt a [Biome](https://biomejs.dev) recommendation. Where the package configures ESLint or Prettier, restore its dependencies. JSON and JSONC only suggest Biome with a Biome configuration. A README and an agent JSON file alone need no JavaScript tools.

</details>

<details class="tool-group"><summary>Ruby, shell and Docker · RuboCop, ShellCheck, Hadolint</summary>

Setup can offer [RuboCop](https://rubocop.org) for Ruby, [ShellCheck](https://www.shellcheck.net) for shell scripts and [Hadolint](https://github.com/hadolint/hadolint) for Dockerfiles. Supply [shfmt](https://github.com/mvdan/sh) if configured in `.editorconfig` or pinned in mise.

</details>

<details class="tool-group"><summary>GitHub Actions · Actionlint and zizmor</summary>

Only YAML files directly inside `.github/workflows/` suggest [Actionlint](https://github.com/rhysd/actionlint). Provide [zizmor](https://docs.zizmor.sh) for workflow security when configured.

</details>

<details class="tool-group"><summary>Rust, Go, Dart, SQL, Protobuf and spelling</summary>

Use `rustfmt`, `gofmt` or `dart format` from the language toolchain. Provide configured project tools for Go packages ([golangci-lint](https://golangci-lint.run)), PostgreSQL migrations ([Squawk](https://squawkhq.com)), Protobuf ([Buf](https://buf.build)) and spelling ([typos](https://github.com/crate-ci/typos)).

</details>

<details class="tool-group"><summary>Security and dependencies · project tools for push and CI</summary>

- [Opengrep](https://opengrep.dev) checks new findings with `.opengrep.yml` or `.semgrep.yml`. [Semgrep](https://semgrep.dev) can substitute when Opengrep is neither pinned nor installed.
- [Trivy](https://trivy.dev) checks Dockerfiles, infrastructure and lockfiles for high or critical findings. Ariki refuses versions 0.69.4 through 0.69.6.
- When lockfiles change, [OSV-Scanner](https://google.github.io/osv-scanner/) compares vulnerabilities with the base. [cargo-deny](https://embarkstudios.github.io/cargo-deny/) checks advisories, bans, licenses and sources in affected Rust workspaces.

</details>

<details class="tool-group"><summary>Coding agents and GitHub status</summary>

You can use Ariki without AI. Supply `claude`, `codex`, `agy` or `cursor-agent` for your chosen integration. [GitHub CLI](https://cli.github.com) (`gh`) publishes commit status with `ariki ci --signoff`.

</details>

### Install tools for your repository

If you approve the full plan, run the command below. To install only selected tools, use your package manager directly. Ariki prefers Homebrew, can use Cargo for some packages and never runs `sudo` or grants tap trust for you.

```bash
ariki setup --yes
```

Setup checks Git and Kimün first. Missing prerequisites or an incomplete plan return a nonzero exit code. Some tools may already have been installed. A zero exit code can still leave optional tools missing.

### Which checks actually ran?

Run `ariki doctor` to check availability. Then run `ariki check` on a saved change. Read the findings alongside your [project settings](/docs/reference/configuration/). Installing a tool alone does not make a check mandatory.

For [local CI](/docs/guides/local-ci/), start on a clean, committed branch in a trusted project. `ariki ci --strict --json` can run project tests and fails on unavailable steps. Review skipped checks separately. Strict mode does not enable disabled checks.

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
