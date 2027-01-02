# Changelog

All notable changes. The format follows [Keep a Changelog](https://keepachangelog.com), and
versions follow [Semantic Versioning](https://semver.org) (before 1.0, a minor version may break).

## 0.30.0 · Choose the next step for your task

Run `ariki guide --task history` to find the command for this checkout.
You can also choose `resume`, `hooks` or `impact`. The default remains `change`.
Git conflicts take priority for every task. Add `--json` to get a stable action
and a human explanation. The guide leaves the suggested command for you to run.

The guide now checks for untracked files and submodule changes even when
Git status normally hides them. Use it in trusted projects. Git may run configured filters.

Before using `ariki wt clean`, run `ariki wt clean --dry-run`. Cleanup keeps a checkout if Git warns during a file listing or if index flags such as `assume-unchanged` or `skip-worktree` can hide local changes. This includes sparse checkouts with skipped entries. Review those files separately. Ariki leaves the flags intact.

## 0.29.0 · Clean worktrees without losing local files

`ariki wt clean` now keeps a worktree when a process works inside it or when Git ignores files there that exist nowhere else, such as `.env` or a local database. The report names the process or the files. Folders that a tool rebuilds, such as `node_modules` and `target`, still go, and so do exact copies of files in the main checkout. Add names or paths with `worktree.also_regenerable`. If Ariki cannot list the processes or the ignored files, the worktree stays.

Cleanup rechecks the checkout before removal. Git can delete the branch only at the inspected commit. A later commit keeps the branch even if the folder is already gone. Neither preview nor cleanup prunes records of missing worktrees. A symbolic link cannot establish that an ignored file has another copy.

## 0.28.0 · Find which Git hooks recorded failures

Add `--git-phases` to `ariki stats --checkout LABEL=PATH` to group local results by Git hook. Use `--until` with a Unix timestamp to repeat a time window. The report reads existing events. Other stats reports stay unchanged.

## 0.27.0 · Check how much of a caller search ran

`ariki graph callers NAME` labels possible calls and warns about namesakes. Add `--json` for aggregate counts and batch status. Partial and unavailable searches exit with a nonzero code. Scripts should check the status before interpreting a zero. This change affects only the caller search. Graph impact, hooks and local history keep their existing behavior.

## 0.26.0 · Compare activity across selected checkouts

Repeat `--checkout LABEL=PATH` with `ariki stats` to see event counts, decisions and latency by alias. Use `--days` to choose a window and `--json` for structured output. The report omits paths, session IDs and costs. Choose aliases you can share.

## 0.25.1 · Find the lines that triggered the block

When the progressive check finds added lines inside a duplicate block, Ariki shows the file path, the full block range and the first overlap. Run `km dups --show-all --format json` to inspect the matching locations. The duplication may predate the edit. The blocking rules and defaults are unchanged.

The Ruby comparison experiment remains an offline research tool. It has no effect on gate decisions.

## 0.25.0 · Inspect one checkout at a time

Run `ariki stats --current-checkout --days 7` inside a Git checkout to limit events, rules, latency and session totals to its recorded root path. The flag works with `--json`. Without it, the report still includes all local checkouts. If Git cannot resolve the root, the scoped command fails.

Linked worktrees have distinct paths. Moving a checkout leaves earlier activity at the old path. Reusing a path can include earlier work. Session totals follow the stored attribution and can include work from other directories.

The site now shows growth across 30 releases through 0.24.1. The installation guide separates preview, tool selection and verification in English and Spanish.

## 0.24.1 · When Stop resets its counter

Stop now resets its counter when it finds no differences from the session baseline among files with uncommitted changes. This can happen after a commit or after restoring files to `HEAD`. Later edits can trigger up to three consecutive blocks in the same session.

## 0.24.0 · Find the failing health check

Run `ariki ci --fresh --json --health-details` to see results and timings for Git base selection, Kimün checks and progressive RuboCop checks. The optional `health_checks` field leaves the verdict unchanged. Omit `--health-details` when sharing reports with older Ariki versions.

## 0.23.1 · Private local telemetry files

Run `ariki stats` to upgrade an existing local telemetry database. Ariki creates new databases with owner-only permissions (0600) and tightens eligible older databases in place. If storage is unsafe, hooks keep their decisions and history may be incomplete.

Hook and status line writes now wait up to 25 ms per SQLite busy wait. If a lock persists, Ariki skips the sample and keeps the original decision. The time limit applies to lock contention only. An absent sample cannot confirm whether a check ran.

## 0.23.0 · Check a CI report when resuming work

Use `ariki handoff --base origin/main` with a local CI report on stdin. A match only compares Git revisions. Run fresh checks before relying on the report.

## 0.22.0 · Choose language tools from project files

Review `ariki setup` before installing. Generic JSON and YAML alone no longer suggest Biome or Actionlint. Check the nearest package configuration and pins if a tool is absent. An incomplete plan returns a nonzero exit code. With `--yes`, setup can install tools for unaffected directories before reporting the error.

## 0.21.0 · Read the configured timeout for each Codex hook

Use `ariki doctor --hooks --codex-inventory-stdin` to see each Ariki handler’s local timeout. Missing or invalid values appear as `unknown`. Check the client event before attributing a failure to a timeout.

## 0.20.0 · Check hooks after an upgrade

Use `ariki sync --check` to find missing hook registrations without changing the project. With `--json`, read `checked` and `not_detected` for scope. Exit 2 means the evidence is incomplete.

## 0.19.1 · Excluded files in Biome

Ariki reports when Biome 2 excludes an entire lint batch. Errors in included files still block the change. If no files were checked, missing or oversized inputs still block it too.

## 0.19.0 · Compare project tables

Run `ariki knowledge check --against reference.md < guide.md` to compare IDs and values across two tables. You can translate descriptions and reorder rows. [Compare project tables](https://ariki.tools/docs/reference/commands/#knowledge)

## 0.18.0 · Check the guard table

Run `ariki knowledge check < rules.md` to compare the first table with the installed guard decisions. Review the examples separately. [Check the guard table](https://ariki.tools/docs/reference/commands/#knowledge)

## 0.17.0 · Guard decisions

Use `ariki explain guard.extra-deny` to understand a block. `ariki guard --json "CMD"` evaluates a command without running it and suggests a next step without printing the project pattern. [Guard decisions](https://ariki.tools/docs/reference/guard-rules/)

Configuration errors can identify a line or setting without repeating source lines or rejected values.

## 0.16.1 · Git gate times

Git gates now record how long they took, so `ariki stats` shows real p50 and p95 times for `git:pre-commit`, `git:commit-msg` and `git:pre-push`. A push includes the time of its review. These rows used to hold 0. Runs recorded before the upgrade still count, but no longer lower the times.

## 0.16.0 · Agent attribution

By default, `ariki init` asks agents to omit automatic AI credits from commits and PR or MR descriptions. Human credits and sign-offs stay intact. [`agent_attribution`](https://ariki.tools/docs/reference/configuration/#agent-attribution)

## 0.15.1 · CI results and Git compatibility

Progressive complexity and maintainability checks now work on full clones with Git older than 2.45. Setting `remote.origin.promisor=false` alone no longer makes a full clone look partial. Ariki stops if a tree needed for a progressive snapshot is missing locally. In a partial clone, fetch the required objects before retrying.

`ariki ci` reports every unavailable scanner, even when another health check fails. The terminal and JSON reports keep both the failure and the missing tools. JSON schema 1 keeps the existing fields. Look up steps by name and status because additional diagnostic rows can shift later checks.

Local CI lists blank lint and test commands as `not_configured`. An explicit blank entry in `ci.steps` fails and identifies its position. Push and doctor also warn about missing tests for tracked `.sh` and `.bash` scripts. If a blank `ci.steps` entry fails, set a command or remove the entry.

## 0.15.0 · Local test queue

Share test slots across terminals and projects on macOS and Linux. Only commands you start with `ariki run --resource tests --` join the queue. [Configure the queue](https://ariki.tools/docs/reference/commands/#test-queue).

## 0.14.0 · Opt-in observation for Codex clients

The Node.js example fetches the hook inventory and pairs events from one Codex App Server thread. Client settings stay unchanged.

`progressive_duplication` now works in full clones with Git older than 2.45, such as 2.43 on Ubuntu 24.04. It used to fail with `Cannot read committed files`. A partial clone still needs Git 2.45, and Ariki now says so.

Shallow clones, the default checkout in GitHub Actions, no longer fail the documentation check or drop health and risk results. Ariki now reads Kimün results separately from its warnings. When Kimün reports an error alongside metrics, the gate shows the reason for the failure.

Local `ariki ci` no longer reuses a pass after the effective policy, `.kimun.toml` or tracked scanner metadata changes. Changes behind a stable shim can still require strict CI. Settings kept out of Git, such as an ignored `.ariki.toml`, could previously certify stricter rules. Expect one fresh run after upgrading. Rust library users: `Review.models` is now a `BTreeMap`.

A push that runs no tests now says so. When a repository has code and `test` under `[checks]` is empty, the push gate and `ariki doctor` name the setting and suggest a command if they detect one. The notice never fails the push. Documentation repositories stay quiet.

## 0.13.0 · Diagnose hook failures

Spot repeated commands in Claude Code and Codex. Distinguish failures from policy blocks in Codex events without running hooks.

When building a Codex App Server client, opt in to `ariki doctor --hooks --codex-stream-stdin` for diagnostics during a session. Your client supplies the events. Ariki cannot attach to an existing terminal or recover earlier failures.

## 0.12.0 · Progressive project health

Opt into score, complexity and maintainability checks independently to keep inherited debt from growing. CI and push checks use the merge base. The new checks require fresh measurements and are off by default. Complexity and maintainability each require a fresh result for every previously measured file still present, including destinations of Git-detected renames. Deleted files need no result. Renames must meet the full target.

## 0.11.0 · Hook diagnostics and installation

`ariki init` appends missing Ariki commands, preserves existing order, matchers and timeouts, and lists events with custom settings or duplicates for review. Before writing project files, it stops on invalid JSON, symbolic links at the hook settings file or its parent directory, or ambiguous commands such as `$HOME/bin/ariki hook codex stop`. Review the named file before retrying. An Ariki handler with the wrong nesting or a missing required type also stops installation.

Run `ariki doctor --hooks` for local registration and activity. To compare one current Codex inventory entry, pipe a single object from the `hooks/list` result’s `data` array into `ariki doctor --hooks --codex-inventory-stdin`. Keep the inventory private. When `command` is absent, `command unverified` limits the trust result to the listed position. A different command leaves discovery and trust unknown. Verify enforcement separately in the client.

## 0.10.0 · Progressive quality and verifiable CI

Projects with existing debt can prevent regressions while cleaning up gradually. Enable progressive checks per project. The default duplication ceiling stays at 5%.

With `progressive_duplication = true`, Ariki compares against the merge base and honors each snapshot’s `.gitignore`. Added lines in duplicate blocks fail even when the ratio falls. Independent Kimün limits still apply.

Use `ariki ci --strict --json` in automation. Strict CI and signoff require fresh results. When a tool is unavailable, local CI can return 0 with status `incomplete`. Strict mode exits 1 and Ariki refuses signoff. Review `skipped` for disabled or unconfigured checks.

Enable `progressive_lint = ["rubocop"]` under `[gate]` only in repositories with Ruby, Prism and RuboCop. Ariki matches each finding within its class and method. Excluded files and incomplete comparisons fail the check. The full project lint command still runs.

Rust library migration for 0.10.0. Read `ci::Step::outcome` instead of the `ok` and `detail` fields. `Report` includes the resolved base. Use `ok()` for complete success and `failed()` for a measured failure.

After upgrading, expect one fresh run because earlier cache entries expire. The commit status description now reports the number of checks passed.

## 0.8.1 · Impact analysis with Kimün

Ariki uses cause codes from Kimün 0.54 to identify which files Kimün analyzed when checking for calls to removed functions. Unknown codes keep name matching active. Earlier Kimün versions remain supported.

## 0.8.0 · Progressive duplication

Set `progressive_duplication = true` in `[gate]` to prevent inherited duplication from growing and block added lines in duplicate blocks on push and in `ariki ci`. Duplication limits in `.kimun.toml` still apply.

## 0.7.3 · Review Git hooks before installation

Run `ariki doctor --hooks` to review Git hook commands and files without executing them. If you see a warning, check the source before installing. Ariki preserves existing hook files.

Ariki checks each directory in the hook path for symbolic links. If you recognize a local Git setup such as Git LFS, review all its commands first. Use `ariki doctor --hooks --approve-commands ID` in your terminal to approve those exact settings for this checkout. Revoke with `ariki doctor --hooks --forget-commands`. An ID is offered only if every detected command matches a recognized Git LFS filter, plain ssh or plain gpg. The shell guard blocks direct approval requests when the agent client forwards them to Ariki.

Ariki repeats the static check at agent session start and before the Stop gate. A warning pauses startup tasks, including scheduled updates. Review the hooks in isolation and start a new session after resolving the warning. This cannot prevent Git or another tool from running hooks independently.

On Git older than 2.54, Ariki only creates new files in Git's default hooks directory. If another manager uses a custom directory, use Git 2.54 or newer to keep it and register hooks by name.

## 0.7.2 · See which hooks ran

Run `ariki doctor --hooks` to compare user and project hooks for Claude Code and Codex. Recent calls stay visible even when the project file is missing.

## 0.7.1 · Choose a status line for your CLI

Run `ariki statusline --config` with `claude`, `cursor`, `agy` or `codex` to print settings without editing your profile. Codex uses native fields.

## 0.7.0 · Diagnose agent hooks

Run `ariki doctor --hooks` to check registrations, simulate a policy decision for four clients and see which hooks actually reached Ariki in this checkout.

## 0.6.0 · Optional updates and project setup

Choose whether Homebrew upgrades Ariki and Kimün on every session start, once a day or never. Updates are opt-in. Setup discovers languages after installing Kimün and can leave existing Git hooks alone.

- Development builds leave the Homebrew update schedule untouched.
- Doctor flags failed version probes. Setup verifies installed tools.
- Guard allows exact read-only Git hooksPath queries and continues to reject changes.

### CI and releases
- Keep the required macOS check on Apple Silicon, build each macOS archive
  natively, cache Rust builds and retry confirmed runner allocation failures.

### Website security
- Updated the static documentation build to Astro 7.5.2 and Starlight 0.43.3.
  Pinned the SVG selector parser to css-what 8.1.0.

## 0.5.2 · reliable Git queries in restricted environments

### Fixed
- [Git queries](src/util/git.rs) read stdout separately from warnings. In macOS
  sandboxes, warnings could hide a deleted import or make a clean checkout
  look dirty to [local CI](src/ci/mod.rs) and [required scans](src/checks/sast.rs).
- [Guide](src/commands/guide.rs) and [staged documentation checks](src/gates/index_docs.rs)
  keep Git diagnostics out of status and file lists. The [index](src/index/state.rs)
  discards incomplete hash batches. The [process runner](src/util.rs) still
  captures diagnostics for other tools.

### Website
- The landing pages introduce manual checks before automation. Both Starlight guides group instructions by task and provide separate command references, troubleshooting pages and release histories.
- The story behind the name now has its own page in English and Spanish.

## 0.5.1 · more precise code graph notices

### Fixed
- `ariki graph impact` keeps name-based results for files where Kimün could not read
  functions. An identically named function in another file can no longer hide a removal.
- When Kimün reports that a deleted file is still imported, Ariki shows the deleted
  path and the files that still depend on it. See [PR #24](https://github.com/ariki-tools/ariki/pull/24).

### Website
- Explore code health, test declarations and fixes through v0.5.0 with a bilingual chart and a downloadable CSV.
- Keep automatic Cloudflare analytics working with the versioned beacon path.
- Add a bilingual search and assistant index, direct links to the name explanation,
  and offline checks for the Pages payload before deployment.

## 0.5.0 · guided checks and shared policies

### Getting started
- Set `stale_docs = true` under `[gate]` to flag changes that leave linked guides
  untouched. Ariki enables this check in its own repository. It is opt-in elsewhere.
- Run `ariki guide` to see a next step based on the state of your Git checkout.
  Try `ariki check --stage` before enabling automatic hooks.
- Teams can run required checks with `ariki policy` or `ariki ci --policy`.
  Keep the policy and its tools outside the checkout. See [Required checks](docs/policy.md).

### Upgrading
- Push checks now evaluate the files you change by default. To keep comparing the
  project score, set `push_scope = "project"` under `[gate]` in `.ariki.toml`.
- After an agent edits a file, Ariki can run the project formatter. Set `format = false`
  under `[hooks]` if you prefer to format manually.

### Docs
- "ariki on ariki": its code-health history, from the ungated prototype (89.2) to 98.3 with
  the code doubled, in the READMEs and on the site. The site's landing names the stack
  profiles, the code graph and the security scans; `site/deploy.sh` runs wrangler with bun.

### Gates
- Right after an agent edits a file, ariki formats it with the project's formatter (ruff or
  black, rustfmt, gofmt, and prettier or biome when the project uses them): no tokens spent on
  layout, and format checks no longer reach the agent. A file that was not formatted before
  the edit is left alone. `hooks.format` turns it off; the commit still checks formatting.
- Stack profiles: golangci-lint (Go packages), squawk (Postgres migrations), zizmor (workflow
  security) and typos (spelling) run on the touched files at edit and at commit, when the
  project chose them: their config file is there, or mise pins them. Each runs from the
  nearest directory with its config, in its compact format, and reports only what the change
  adds (golangci-lint with `--new-from-rev=HEAD`, typos filtered to added lines). A hook never
  installs a missing pinned tool. `checks.profiles` turns it off.
- Security at push and in `ariki ci`, on what the push changes, when the project chose it:
  opengrep with the project's own rules (`.opengrep.yml` or `.semgrep.yml`, new findings only,
  semgrep as fallback), and trivy for Dockerfiles, IaC and lockfiles (`trivy.yaml`,
  `.trivyignore` or pinned; high and critical). The compromised trivy releases 0.69.4–0.69.6
  are refused without running them, as the mise pin or the install path tells the version;
  pin trivy with mise so the version is always known. `checks.security` turns it off.
- Every linter the project pins with mise runs through `mise x`, at the project's version; a
  shim with no global version no longer fails to start.
- buf joins the stack profiles: with a `buf.yaml`, `buf lint` runs on the touched `.proto`
  files from their module, and reports what lands on the lines the change adds.
- shfmt formats edited shell scripts and checks them at commit, when the project chose it:
  shfmt keys in `.editorconfig` (`switch_case_indent`, `binary_next_line`…) or a mise pin.
- Every formatter the project pins with mise runs through `mise x`, as the linters do.
- The code graph asks kimün first: the session's changes go to `km impact` as a patch, and
  the functions it reports removed come with the files that still call them, as kimün
  resolves them through imports (Python and Elixir). A Python function moved to
  another module is reported, since its importers break; name matching alone took it for a
  move. ast-grep's name matching covers the rest.
- Precise indexes, built ahead of time: `ariki index` runs the SCIP indexers the project chose
  (pinned in mise, or listed in `[index] tools`: scip-go, scip-dart, scip-typescript,
  scip-python, rust-analyzer) in each project root they apply to, and keeps each index by the
  state of the code it read: the commit's tree, plus a digest of whatever differs from it on
  disk, read without writing anything into git. A commit (the new named hook `ariki-index`)
  and a session start run it in the background, never inside a gate, and only the indexers
  you ran by hand once in that clone: a repository, or a branch pulled later, cannot start
  its own toolchain alone. An index of code that changed during the run is not kept. An index is
  written to a temporary file and kept only when the run succeeds; one run at a time, the
  newest three states kept. `--status` shows the last run. They are what
  kimün will read to tell methods and interfaces apart, which syntax cannot. On a Go service of
  about 40 packages, scip-go takes a third of a second.
- Dependencies at push, when the push changes a lockfile and the project chose the tool:
  osv-scanner (`osv-scanner.toml` or a mise pin) reports the known vulnerabilities the push
  adds, judged against the base lockfile, and cargo-deny (`deny.toml`) checks the project's
  advisories, bans, licenses and sources when `Cargo.lock`, a `Cargo.toml` or `deny.toml`
  changes, once per workspace the push touches (the whole workspace: a new advisory on an
  untouched crate fails too). Each lockfile is scanned on its own; a scan that fails, now or
  at the base, is a note, never a comparison against nothing. A lockfile change adds 10 to
  the review's risk. Part of `checks.security`.
- `ariki doctor` lists the stack tools the repository chose (the stack profiles, shfmt,
  opengrep, trivy): the file or mise pin that chose each, its pinned version, and whether it
  is installed. A mise shim with no version here shows as such, not as installed.
- The code graph: when an agent finishes, ariki names once the calls its change left behind,
  of functions it removed or whose signature it changed, with the function each call sits in;
  a second stop with the same calls passes. The review prompt gets the same list, and each
  call adds 2 to the risk (up to 15). `ariki graph callers NAME` and `ariki graph impact
  [--base REF]` answer on demand. No index and no daemon: ast-grep reads the files git says
  name the function (Rust, Python, Go, TypeScript, JavaScript, Ruby), in under a second.
  Names are matched as names; a name defined more than once is not followed, and one that
  more than 200 files name is reported without its calls. `checks.graph` turns it off.

### Fixes
- The commit gate's gofmt check failed nothing: `gofmt -l` lists unformatted files and
  exits 0. A tool that answers with a list now fails when the list is not empty.
- The push gate judges the files a push adds or modifies (`gate.push_scope = "changed"`, the
  new default): one that ends below the project score fails it. Deleting files that scored
  above the average no longer fails a push by lowering the mean. `push_scope = "project"`
  keeps the old project-score comparison with `push_tolerance`.

## 0.4.1 · lean CI, JS runner from the lockfile

### Fixes
- JavaScript projects run their scripts with the runner their lockfile names (bun, pnpm, yarn,
  npm); with no lockfile, bun when it is installed. pnpm and yarn projects used to get npm.
- The CI workflow `ariki init --ci` writes is leaner: `actions/checkout` v7 (Node.js 24), kimün
  in one line, no informative-only step.

## 0.4.0 · rules for agent mistakes

### Gates
- Rules for the mistakes coding agents make and linters miss, run with ast-grep at edit, change
  and stage: focused tests (`.only`), skipped tests, empty catches and `except: pass`, `_ = err`,
  debugger calls (`debugger`, `dbg!`, `breakpoint()`, `binding.pry`), and `todo!()` or
  "not implemented" stubs, in TypeScript, JavaScript, Rust, Python, Go and Ruby. Only what lands
  on the lines a change adds counts; errors block, skipped tests are reported. A project's own
  `sgconfig.yml` rules run too. `checks.agent_rules` turns it off.

### Fixes
- `ariki wt sync` no longer refuses to fast-forward because of an untracked file.
- A linter that cannot start (not installed, or a version-manager shim with no version set) is
  a note, not a failed check.

## 0.3.0 · first public release

### Gates
- Tiered feedback for coding agents and git: edit (linters, cognitive complexity), change (what
  the session changed), stage (only what the commit holds), push (code health, duplication,
  infra smells, dead doc links, agent context budget, lint, tests), risk-routed agentic review.
- The stop gate judges only what the session changed (a baseline is taken at session start) and
  never blocks a session in plan mode.
- At commit, linters another hook manager already runs (pre-commit, lefthook, husky,
  lint-staged, simple-git-hooks) are skipped; `checks.skip_duplicates` turns it off.

### Way of working
- `ariki wt new|list|sync|clean`: every change in its own worktree; main is protected
  (`worktree.protect_base`); sync keeps the base and branches current; clean removes only what
  landed (merged, rebased or squashed).
- Stacked branches follow their parent (`--from`, the upstream, or the pull request's base);
  `worktree.update = auto|merge|rebase`.
- `ariki ci`: the push tier, secrets, lint and tests in parallel on HEAD, cached by tree;
  `--signoff` sets the `ariki/ci` commit status on GitHub.
- just as the task runner: `ariki init` writes a justfile per ecosystem (Rails, Rust, Node,
  Python, Go, Elixir) or reads the existing one; checks call `just lint` and `just test`.

### Respecting the project
- `ariki init` keeps hook managers, style configs (eslint, prettier, black), lint and test
  commands, agent settings, existing files and the user's status line.
- `ariki setup` installs only what the repository needs, with Homebrew or cargo, never sudo.

### Security
- Git hooks are written into each clone's `.git/config` with an inline command. Versions 0.1–0.2
  (never published) kept them in a versioned file included with `include.path`, which would let
  any branch set `core.fsmonitor` and run code on checkout; `ariki init` migrates it away and
  `ariki doctor` warns about any include of a file in the working tree.

### Agents
- Claude Code (verified end to end), Codex, Antigravity and Cursor adapters; guard rules before
  every shell command; a session briefing; the status line; local telemetry and `ariki stats`.
