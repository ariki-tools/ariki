# 0007: Language profiles across Ariki

- Status: accepted ([decision](https://github.com/ariki-tools/ariki/pull/49))

## Motivation

A first-time user with a README and agent settings should see no JavaScript
tool recommendation. A team with two TypeScript packages may need Biome in
one and already have ESLint in the other. A centrally provisioned build
should explain the same choices without installing either tool.

In [Ariki 0.10.0](../../CHANGELOG.md#0100--progressive-quality-and-verifiable-ci),
[setup](../../src/setup/catalog.rs) maps repository-wide Kimün language
names to packages. [Lint](../../src/checks/lint.rs) and
[formatting](../../src/checks/formatters.rs) use file kinds and project
style. [Doctor](../../src/checks/choices.rs) also inventories configured
tools. The existing [stack profiles](../../src/checks/stacks.rs) already
match files, look up ancestor configuration and choose working directories.

A language count cannot tell which package needs a tool, whether the
project already provides it or whether any enabled check would use it.
This RFC proposes a shared answer. The new tables below are design
examples. Ariki 0.10.0 rejects them.

## Observing a selected check

The optional CI details report the [progressive Ruby gate](../../src/checks/progressive.rs)
only when it applies or fails during preparation. Selection alone is not
execution evidence. An omitted row cannot establish that a provider passed.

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
- Keep profile errors consistent with [configuration diagnostics](../../src/config/diagnostics.rs). Report a line number or setting path when available without copying source lines or values.
- Extend [config parsing](../../src/config.rs) with typed modes and validated
  keys after the existing recursive table merge. Reject unknown IDs,
  duplicate keys, wrong types and invalid paths with the offending key.
  Never silently broaden a typo to auto. Older binaries reject this table.
  Upgrade all readers before committing it. Removing the table restores auto.
- Keep profiles independent of `worktree.regenerable`. What `ariki wt clean` may delete is a list of
  names in the configuration and never follows from the detected languages.
- Keep repository-wide commit attribution independent of language selection. A change to a profile must never modify agent credit preferences.
- Keep profile maps in deterministic key order, as Ariki does for
  `Review.models`. Two processes loading the same configuration must
  agree on the effective policy fingerprint. Changing a selected provider
  must invalidate a cached pass. CI also checks the configuration file
  itself, so even a formatting change can require a fresh run.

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

The [test command detector](../../src/project/suite.rs) can suggest a
command from a recipe, a package script or a manifest. A suggestion is
not evidence that a tool is installed or that a suite passed. Keep this
advice separate from profile activation. A blank or placeholder npm
script must leave other detected suites eligible for a suggestion.
A tracked shell script can trigger the missing tests notice without
activating a language profile or authorizing an install.

Ariki's [CI workflow](../../.github/workflows/ci.yml) runs the Codex
observer tests with Node.js on both native macOS images. Runner selection
does not change the language requirements. Classify the workflow file under `workflows`
and its tracked `.mjs` test files under `javascript`. Invoking Node.js in
a workflow must never install a formatter or select one for the YAML file.

### One decision per path

1. List eligible regular files in the requested snapshot.
   For setup and doctor use
   [Git's file inventory](https://git-scm.com/docs/git-ls-files) with
   `git ls-files -z --cached --others --exclude-standard`. Check exit
   status, parse stdout alone, deduplicate and sort without trimming.
   Exclude deleted files, submodules, symlink components and dependency
   trees (`node_modules`, `vendor`, `.venv`, `target`). Hooks and gates
   use only their existing eligible paths with the same exclusions.
   Read staged targets from the index and committed targets from the
   selected tree. Preserve partial-stage safeguards. Never scan the entire
   repository on edit.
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

### Provider identity and pinned versions

Resolve a tool's source before looking for an executable. Keep an existing
project-local provider such as package ESLint. For tools with mise support,
read the nearest applicable [version declaration](../../src/project/mise_tools.rs)
up to the root, even if mise is absent. Record its relative file, tool key
and requested version separately from the observed version. Only an
unmanaged tool may use a PATH fallback.

For example, two Go modules can request different golangci-lint versions.
Group by module and pin, even on a machine with just one version installed.
A missing manager, unavailable exact version or mismatched executable
leaves that action unavailable. A range or alias stays a selector until
resolved. Never describe it as a verified exact version. If the provider
cannot safely verify a selection, show the reason and leave it unresolved.
Keep [automatic installation disabled](../../src/project/mise.rs) when
executing a pinned tool. Never grant trust or rewrite a pin.

### Simulating a plan

Use the allowlist above with default checks enabled. The web package
configures ESLint but has yet to install it. The API pins Ruff 0.9.1
while only Ruff 0.9.2 is on PATH. The simulated lint plan explains
each decision.

| Target | Deciding evidence | Result |
| --- | --- | --- |
| `apps/web/src/main.ts` | `apps/web` selects auto, `apps/web/eslint.config.js` selects ESLint | Missing project dependency. Restore it in the package. |
| `apps/web/fixtures/test.ts` | The deeper fixtures override selects off | Skip without probing ESLint. |
| `apps/web2/main.ts` | Root default is off | Skip. The directory name only shares a prefix. |
| `services/api/main.py` | Python is on, `services/api/mise.toml` requests Ruff 0.9.1 | Report the missing pin even if PATH has Ruff 0.9.2. |

Simulate removing the Ruff pin in memory. Only the last row changes.
It now selects Ruff 0.9.2 from PATH. Simulate a second machine with
Homebrew and no Ruff. The same unpinned row proposes `brew install ruff`.
Disabling lint alone still leaves a formatting reason. Disabling format
writes as well removes that package from the plan. Compare decisions by
path and action to show which setting changed the result.

Simulation uses supplied availability facts
or reports unknown. It runs no project tools, installers or network probes
and writes no settings.

### Extending the registry

Keep the core responsible for mode resolution, grouping and outcomes.
A built-in entry maps a stable ID and target predicate to action providers.
Each provider declares its switches, project markers, supported version
source, working directory rule and optional catalog key. Reuse existing
argument builders and output parsers. A missing installer mapping means
manual provisioning. A new language can ship with checks alone.

Require a matching fixture, a near miss, a disabled case and a project
override for each addition. Test shared providers once per distinct scope
and version. Reject duplicate IDs and ambiguous ownership of the same
action at registry validation. Keep all executable and installer choices
in compiled code. No plugin loader, new runtime dependency or user-defined
command syntax is needed.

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

### Interaction with quality gates

Ariki 0.12.0 added progressive project health. Keep `progressive_score`,
`progressive_complexity` and `progressive_maintainability_min` independent
of language selection. Disabling a profile must preserve the configured
health comparison and its requirement for fresh CI measurements. Keep the
maintainability threshold within the existing 0 to 100 range.

Apply [progressive lint](../../src/checks/progressive.rs) only to selected
RuboCop actions after `checks.linters` and duplicate suppression. Setting
`gate.progressive_lint = ["rubocop"]` chooses a comparison strategy.
It cannot enable Ruby, install tools or suppress the full project lint
command. Use the current selection for both sides of a comparison.
Preserve the index versus HEAD comparison at stage and the merge base
versus HEAD comparison for committed changes. An incomplete RuboCop
comparison still fails.

Keep [CI outcomes](../../src/ci/outcome.rs) distinct. A disabled action is
skipped. An unavailable tool for a planned CI step can leave local CI
incomplete. A measured failure takes precedence. Preserve fresh results
for strict CI and signoff. Check `ariki ci --strict --json` against
the selected plan. A missing prerequisite must never become a cached pass.

Read [health results](../../src/ci/health.rs) by name and status. A single
health check can report more than one unavailable scanner, including when
the check fails. Compare the [planned tasks](../../src/ci/plan.rs) with the
[executed steps](../../src/ci/steps.rs) by task identity. Extra diagnostics
must neither renumber project tasks nor qualify for [reuse](../../src/ci/reuse.rs).
Only [project commands and the secret scan](../../src/ci/execute.rs) run
as individual tasks outside the health check.

### Installation contract

1. **Plan.** Keep Git and Kimün prerequisites separate. Recompute after
   bootstrap. Without a root, with invalid configuration or after failed
   inventory, explain the gap and install no language tools. Kimün remains
   required for health. Its optional language summary never overrides paths.
2. **Authorize.** Only an explicit `ariki setup --yes` authorizes installs
   for that invocation. Configuration, a prior preview and a positive
   profile decision grant no consent. Show the affected scopes, actions,
   package and exact manager arguments before applying a step.
3. **Apply.** Recheck eligibility and availability. Drop obsolete requests.
   If a provider or package changes after planning, stop that step and
   require a fresh plan. Deduplicate identical manager and package requests
   across scopes. Only missing unmanaged tools with live targets, enabled
   actions and a built-in [installer mapping](../../src/setup.rs) qualify.
   Use fixed arguments with trusted Homebrew or locked Cargo outside the
   checkout. Never use sudo or run checkout scripts. Leave dependencies,
   pins and toolchain components to their project owners.
4. **Verify.** Check the selected executable and requested version after
   installation. Report a failed command or failed verification once with
   all affected scopes. Preserve prerequisite readiness separately.
   A second run should issue no installs for verified tools.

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
until every consumer honors it. Keep hook diagnostics independent.

- Parse all examples and test invalid modes, unknown IDs, traversal,
  inheritance, sibling prefixes and explicit re-enabling.
- Compare decisions across consumers for JSON-only docs, ordinary YAML,
  mixed JS packages, Black with lint disabled, Go with a missing pin,
  ignored dependencies, filenames with whitespace and a failed Git listing.
  Require zero unexplained mismatches. Test new files without Kimün counts.
- In isolated homes with fake managers, assert zero installs without consent,
  one per eligible package with consent and zero for disabled, pinned,
  project-managed or targetless choices. Simulate failed verification,
  a changed provider and an idempotent second run.
- Replay the example with and without a pin. Assert the exact affected
  paths and reasons, zero writes during simulation and identical selection
  in the real preview. Test a conflicting PATH version and missing mise.
- Count subprocesses on a single edit in a large fixture. Require zero
  inventory or language census calls and no new tool probes for unrelated
  languages. Compare median and p95 edit time against the same baseline.
  Keep Kimün at A++ with no score regression and pass local CI.

## Setup preview boundary

The first increment reports scopes with invalid settings and retains recommendations for other directories. Setup can notice a nested provider or pin before the runtime lint gate supports it. Check root lint separately. A setup recommendation cannot demonstrate that a particular file was checked.
