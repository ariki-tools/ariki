# 0007: Language profiles across Ariki

- Status: proposed

## Motivation

A first-time user with a README and agent settings should see no JavaScript
tool recommendation. A team with two TypeScript packages may need Biome in
one and already have ESLint in the other. A centrally provisioned build
should explain the same choices without installing either tool.

Today [setup](../../src/setup/catalog.rs) maps repository-wide Kimün language
names to packages. [Lint](../../src/checks/lint.rs) and
[formatting](../../src/checks/formatters.rs) use file kinds and project
style. [Doctor](../../src/checks/choices.rs) also inventories configured
tools. The existing [stack profiles](../../src/checks/stacks.rs) already
match files, look up ancestor configuration and choose working directories.

The local setup proposal on `feat/codex-hook-labels` filters recommendations
by enabled checks, formatter use, project style and actual workflow paths.
Keep those cases as regression tests. Its root-wide policy cannot explain
which package needs a tool. Move that decision into one per-path resolver
when implementing this RFC. This proposal changes no runtime behavior.

## Design

### Configuration contract for review

Reserve one new top-level table in the root `.ariki.toml`. The following
is the entire proposed default in [the template](../../templates/ariki.toml).

```toml
[profiles]
default = "auto"
```

Most repositories can omit the table. To turn off Ruby everywhere and
declare Python even before the first source file arrives, use

```toml
[profiles]
ruby = "off"
python = "on"
```

For an allowlist with a nested exception, use

```toml
[profiles]
default = "off"
rust = "on"

[profiles.paths."apps/web"]
javascript = "auto"

[profiles.paths."apps/web/fixtures"]
javascript = "off"

[profiles.paths."services/api"]
python = "on"
```

- `default` accepts only `"auto"` or `"off"` at the root. It covers every
  unassigned ID, including IDs added in later releases.
- Each ID accepts exactly `"auto"`, `"on"` or `"off"`. Auto requires evidence
  below. On declares intent and allows compatible targets even without
  strong evidence. Without targets, show the declaration with no tool
  action. Off removes that profile's recommendations and Ariki-managed
  actions, including formatting. It cannot edit a project's own tasks.
- Resolve **each ID separately**. The deepest matching directory setting
  wins, followed by the root ID, then the default. A child may re-enable a
  parent exclusion. An omitted ID inherits. Order never matters.
  In the example, `apps/web2` stays Rust-only, Rust remains enabled in
  `apps/web/fixtures`, and Python is confined to `services/api`.
- `paths` maps literal, case-sensitive, repository-relative directory names
  to ID settings only. Match whole components. Use quoted keys and forward
  slashes. Reject empty components, dot components, absolute paths, drive
  prefixes, backslashes, globs and control characters. A missing directory
  is inert. Never follow links to discover a scope. No nested Ariki files.
- Extend [config parsing](../../src/config.rs) with typed modes and validated
  keys after the existing recursive table merge. Reject unknown IDs,
  duplicate keys, wrong types and invalid paths with the offending key.
  Never silently broaden a typo to auto. Older binaries reject this table.
  Upgrade all readers before committing it. Removing the table restores auto.

### Built-in IDs and evidence

Use one small static Rust registry. Each entry owns the ID, target predicate
and applicable action providers. A matching source path is sufficient even
in a small minority language. No percentages or minimum line counts.

| ID | Automatic targets | Candidate tools |
| --- | --- | --- |
| `python` | `.py` | Ruff, Black |
| `javascript` | `.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`, `.tsx`, `.css` | Biome, ESLint, Prettier |
| `ruby` | `.rb` | RuboCop |
| `rust` | `.rs` | rustfmt |
| `go` | `.go` | gofmt, golangci-lint |
| `dart` | `.dart` | Dart |
| `shell` | `.sh`, `.bash` | ShellCheck, shfmt |
| `docker` | basenames starting with `Dockerfile` | Hadolint |
| `workflows` | direct `.yml` or `.yaml` children of root `.github/workflows/` | actionlint, zizmor |
| `sql` | `.sql` under a directory starting with `migration` | Squawk |
| `protobuf` | `.proto` | Buf |

JSON and JSONC are secondary JavaScript targets. In auto mode require
applicable Biome or Prettier configuration for those files and use only
the configured providers. Explicit on also permits the default JSON lint
provider. An unrelated JS file elsewhere cannot activate agent settings.
Generic YAML never activates workflows, even with explicit on. These rules
intentionally narrow today's file matching. A manifest, pin or Kimün count
alone may explain a detected technology but cannot justify an install.

### One decision per path

1. Build a snapshot of eligible regular files. For setup and doctor use
   [Git's file inventory](https://git-scm.com/docs/git-ls-files) with
   `git ls-files -z --cached --others --exclude-standard`. Check exit
   status, parse stdout alone, deduplicate and sort without trimming.
   Exclude deleted files, submodules, symlink components and dependency
   trees (`node_modules`, `vendor`, `.venv`, `target`). Hooks and gates
   use only their existing eligible paths with the same exclusions.
   Preserve partial-stage safeguards. Never scan the repository on edit.
2. Resolve each target's mode and nearest relevant project choices from
   its directory up to the repository root. Cache ancestor facts per
   invocation. Use [project detection](../../src/project/mod.rs) and
   existing tool anchors. Choose the nearest style declaration per family,
   so a nested ESLint config can replace root Biome without affecting a
   sibling. Ignore unrelated manifests when finding declarations, as in
   [Ruff's config discovery](https://docs.astral.sh/ruff/configuration/#config-file-discovery).
   Parse bounded data only. Never evaluate project config to detect a tool.
3. Preserve current same-directory style rules. Biome wins JS lint when
   configured. Otherwise ESLint or Prettier displaces fallback Biome.
   Prefer Prettier for formatting, then configured Biome. Black without
   Ruff takes Python formatting and format checks, while Ruff still lints.
   Keep existing stack config or mise pin requirements, including for
   explicit on. Preserve project binaries, supported pins and tool-specific
   working directories. A missing project provider stays missing.
4. Intersect actions with existing switches. `checks.linters` controls
   built-in lint and format checks, `hooks.post_edit && hooks.format`
   controls format writes, and `checks.profiles` still controls optional
   stack checks. No mode overrides a disabled switch. Keep cross-language
   typos under `checks.profiles` alone. Leave security, secrets, agent
   rules, graph, indexers, Kimün gates and explicit project commands
   independent. Turning off all language profiles leaves those intact.
5. Return ordered decisions containing path, ID, effective mode and source,
   evidence, action, tool, provider, working directory and reason for
   selection or suppression. Separate availability from selection.
   Batch only identical actions, providers, versions and working directories.
   Retain per-path reasons. Apply existing stage duplicate suppression
   and edit formatting safeguards at execution time.

The core handles modes, grouping and policy. Providers reuse existing
argument builders and output parsers. Adding a language requires a registry
entry, fixtures and documentation. No new runtime dependency, plugin loader,
repository-supplied executable, package name or command syntax.

### Consumers and authorization

| Consumer | Use of the same decisions |
| --- | --- |
| `ariki setup` | Group missing tools with the scope, reason and proposed installer command. Preview only. |
| `ariki doctor` | Show selected, disabled, missing and project-managed tools with evidence. Keep hook diagnostics independent. |
| Edit, Stop, Git and `ariki check` | Filter to the actions already run at that tier. Preserve existing skip and failure semantics. |
| Push and CI | Use the same resolver wherever language checks run. Preserve existing gate scope and project lint/test commands. Never provision implicitly. |

For identical paths, configuration and project files, all consumers must
agree on selection before tier filtering. A developer's untracked file or
a different PATH can explain different inventory or readiness. Neither
should change the provider chosen for a shared path.

Only an explicit `ariki setup --yes` authorizes applying that invocation's
plan. The repository cannot grant consent. Keep Git and Kimün prerequisites
separate and re-evaluate after bootstrap. Without a root, with invalid
configuration, or after failed inventory, explain the gap and install no
language tools. Kimün remains required for health. Its language summary
is optional context and never overrides path evidence.

For each missing tool require an enabled action with a real target and
a built-in installer mapping. Deduplicate identical package requests
across scopes. Show manual guidance for project dependencies, pins,
toolchain components and unsupported installers. Never replace them with
global alternatives. Keep the existing Homebrew or locked Cargo routes,
use fixed argument vectors and trusted manager paths outside the checkout,
and verify availability after installation. No sudo, package scripts from
the checkout or implicit downloads during discovery. A failed optional
install remains visible without changing prerequisite readiness.

## Alternatives

- Extending setup's language map alone keeps two sources of truth and
  cannot separate sibling packages.
- One global list of enabled languages loses nested exceptions. Directory
  overrides solve this without glob precedence or workspace-specific parsers.
- External plugins add executable trust, versioning and distribution work
  before a second implementation needs them.

## How we will measure it

Start with parser and resolver fixtures, then migrate setup and doctor,
then existing action dispatch. Keep the new configuration unavailable
until every consumer honors it. Coordinate these changes separately from
hook diagnostics and progressive lint in PR #44.

- Parse all examples and test invalid modes, unknown IDs, traversal,
  inheritance, sibling prefixes and explicit re-enabling.
- Compare decisions across consumers for JSON-only docs, ordinary YAML,
  mixed JS packages, Black with lint disabled, Go with a missing pin,
  ignored dependencies, filenames with whitespace and a failed Git listing.
  Require zero unexplained mismatches. Test new files without Kimün counts.
- In isolated homes with fake managers, assert zero installs without consent,
  one per eligible package with consent and zero for disabled, pinned,
  project-managed or targetless choices. Simulate failed verification.
- Count subprocesses on a single edit in a large fixture. Require zero
  inventory or language census calls and no new tool probes for unrelated
  languages. Compare median and p95 edit time against the same baseline.
  Keep Kimün at A++ with no score regression and pass local CI.
