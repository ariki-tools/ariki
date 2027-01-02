# Launch checklist

## Release checklist

1. Review changes since the latest tag. Include merged features only. Call out changes
   to defaults and how to retain previous behavior. Update Cargo.toml, Cargo.lock,
   CHANGELOG.md, README.md, LEEME.md and the English and Spanish pages in one release PR.
2. Run `just lint`, `just test`, `just health` and `ariki check --stage`. Confirm the
   score holds or improves and check every route in the generated sitemap. Merge after approval and green CI.
3. From a clean checkout of the approved main commit, confirm the tag is unused.
   Push an annotated version tag matching the crate version. Verify the four archives,
   checksums, installer, Homebrew formula and crates.io version before announcing it.
4. Run `just site` from that same commit. Check the version on /, /es/, /docs/changelog/ and
   /es/docs/changelog/ at https://ariki.tools. Confirm the name links open /name/ and /es/name/.
   From each `#dogfood` chart, follow the links to the release table and then
   to the interactive archive in the same language. Keep the release notes in
   `site/src/content/docs/docs/changelog.md` and `site/src/content/docs/es/docs/changelog.md`.
   Update both command references when the CLI changes.
   Record the release link and deployment result. If a step fails, retry that step
   without moving the tag or republishing an existing crate.


## Website checks

Compare both home pages with the [brand brief](../brand/README.md#what-the-home-page-promises)
and [product vision](architecture/vision.md).
A new reader should be able to explain why Ariki matters as a project grows
before reading the first command. Check the same promise in the page title
and the social preview. Follow the illustration link to the measured example.
Open the installation guide from both homepages. Check the tool groups with
the keyboard and confirm the preview is separate from the install command.
Compare the examples with the current `ariki setup` and `ariki guide` output.
Keep the illustrative 500th commit separate from the 48 observed Rust commits.

Build with Node.js 22.23.4 or newer and Bun. Keep the [site manifest](../site/package.json)
and [frozen lockfile](../site/bun.lock) together. For a dependency update, run
`bun audit` in `site/` and `just site-check` at the repository root. Verify the
search index, both languages and SVG rendering before deploying the static output.

The site pins `css-what` to 8.1.0 because SVGO and css-select still request the
affected 7.x line. Remove the override when both resolve a patched version on
their own, then repeat the audit. The [SVG test](../tests/svg-selector.mjs)
runs before every site build through `site/deploy.sh`. It checks that the optimizer
styles only the shape selected by a child and attribute selector.

Open the name link from both home pages and both guides. It should load
`/name/` or `/es/name/` directly. Switch languages on the new page and
follow the link back to the guide. Check the sitemap and both assistant guides.

The release chart at `#dogfood` covers 30 releases from v0.5.0 through
v0.24.1. Reproduce its CSV using the instructions in `site/tools/releases.py`
with a full clone, Python 3.12+ and Kimün 0.55.0. Show the last measured
release explicitly. Keep the same measurement policy across the series.
On both home pages, check the SVG and download `/assets/releases.csv`.
Follow the link to `/releases/` or `/es/releases/`. Compare the 30 table rows
and commit links with the CSV. Check the measurement instructions and confirm
that the table and home page offer the same download.

From each table, open `/history/` or `/es/history/`. Only these two pages
should load `/assets/history.js`. The interactive chart covers the first
49 commits through v0.5.0. Its CSV is a fixed snapshot, independent of
the current release. `site/deploy.sh` builds the
Astro + Starlight site into `site/dist/` and bundles `site/public/assets/history.js`,
`site/public/assets/history-data.js` and the CSV together.
Check that moving the slider updates the link to the selected commit. If
`/assets/history.csv` fails to load, the static SVG should remain visible
with a short notice.

To audit a point, count
from 1 in `git rev-list --first-parent --reverse v0.5.0`. Unpack the corresponding
`git archive` in a fresh directory. Run Kimün 0.53.0 with `km score --format json`
(score and total_loc) and `km infra smells --format short` (files and total).
Use the commit subject prefix `fix` with optional scope and breaking marker,
including `fix(security)!` in both fix columns. Count tracked Rust lines matching
`^[[:space:]]*#\[test\]` with `git grep` at that commit. The Python row has no Rust
test count. Keep both SVGs, the CSV and the snapshot assertions in sync.

Run `just site-check` with Bun, Node.js and Python 3.9+ to build and test the Pages payload.
The build installs dependencies from the frozen lockfile. The tests in `tests/site.py`
check translated routes, the legacy configuration anchor, and language-specific
assistant links. Both home pages and release histories must match Cargo.toml. Both `just test` and `just site` run these checks. Keep canonical URLs,
translations, structured data, `sitemap.xml` and both `llms.txt` guides aligned.
Check the first task and the complete localized index in both assistant guides.
The published-site tests follow the history example from each home page to
its command reference and check that both assistant guides include
`ariki guide --task history --json`. Keep version numbers and release notes in the localized
changelogs linked from each guide. Check both guides against the release and
update affected tasks in place. Each guide has a 4,608-byte UTF-8 budget.
Use the assistant guides as short entry points. Keep the complete instructions
in the human guides. Check both languages on mobile and desktop.

1. In a preview, verify the name links from each page, the two charts and the
   language switch. Fetch the sitemap, robots file and both plain-text guides.
   Confirm an unknown URL returns HTTP 404.
2. Use [Pages Web Analytics](https://developers.cloudflare.com/pages/how-to/web-analytics/)
   automatic injection. Avoid a second script tag. On an enabled hostname check
   the injected module has integrity metadata and loads successfully. Check the
   same-origin POST to `/cdn-cgi/rum` in the browser Network panel after navigation.
   A GET does not test ingestion. Confirm traffic in the Web Analytics dashboard.
3. Keep the [beacon CSP](https://developers.cloudflare.com/web-analytics/faq/)
   restricted to the filename and versioned paths. Avoid `no-transform` on HTML.
   If an extension reports a violation, compare a clean browser profile before
   changing CSP. Respect visitor privacy settings and content blockers.

The following sections record the original launch of version 0.3.0.

## Ready in the repository (0.3.0)
- Rust binary, 78 tests, code health A++, clippy with warnings as errors; `just ci` passes.
- CI (`ci.yml`): fmt, clippy and tests on Linux and macOS; DCO on pull requests.
  `ariki.yml`: the health gates on pull requests.
- Release (`release.yml`, on a `v*` tag): binaries for macOS and Linux (arm64, x86_64),
  checksums, GitHub release with `install.sh`, Homebrew formula, crates.io.
- `install.sh` (checksum-verified), `ariki setup`, the site in `site/` with `site/deploy.sh`.
- Governance: LICENSE (MIT), GOVERNANCE, CODE_OF_CONDUCT, SECURITY, CODEOWNERS, CHANGELOG.

## Steps
1. **Email.** Cloudflare → ariki.tools → Email → Email Routing → enable, then add the routes
   `andres@`, `hola@`, `conduct@`, `security@` → the maintainer's inbox (confirm the destination
   address from the email Cloudflare sends). GitHub → Settings → Emails → add and verify
   `andres@ariki.tools`. *Check:* a test email to `hola@ariki.tools` arrives.
2. **Repositories** (from the main checkout, on `main`):
   ```bash
   gh repo create ariki-tools/ariki --public --source . --remote origin --push \
     --description "Keep code quality at its best while AI agents write it" \
     --homepage https://ariki.tools
   gh repo edit ariki-tools/ariki --add-topic ai-agents,claude-code,codex,git-hooks,code-quality,quality-gates,rust
   gh repo create ariki-tools/homebrew-tap --public --description "Homebrew formulae for ariki" --add-readme
   git remote set-head origin main
   ```
   *Check:* the `ci` workflow on `main` is green in the Actions tab.
3. **Repository settings.** Security → enable private vulnerability reporting. Branches → add a
   rule for `main`: require a pull request, require the checks `test (ubuntu-latest)`,
   `test (macos-latest)`, `dco` and `kimun`, no force pushes, no deletions.
4. **Secrets** (ariki → Settings → Secrets and variables → Actions):
   - `HOMEBREW_TAP_DEPLOY_KEY`: the private half of an SSH deploy key whose public half is a
     deploy key with write access on `ariki-tools/homebrew-tap` (no personal token):
     `ssh-keygen -t ed25519 -N "" -C "ariki release" -f tap_key`, then
     `gh repo deploy-key add tap_key.pub --repo ariki-tools/homebrew-tap --allow-write --title "ariki release"`,
     `gh secret set HOMEBREW_TAP_DEPLOY_KEY --repo ariki-tools/ariki < tap_key`, and delete both files.
     Deploy keys must be allowed in the organization (Settings → Deploy keys). The release job
     forces post-quantum key exchange; GitHub does not take post-quantum (ML-DSA) keys yet, so
     the key is Ed25519 until it does.
   - `CARGO_REGISTRY_TOKEN`: crates.io → Account Settings → API Tokens, scopes publish-new and
     publish-update (log in to crates.io with GitHub first).
5. **Site.** Review the English and Spanish pages together. After merge, a maintainer
   with access to the existing Cloudflare Pages project can run `just site` from a clean
   checkout of main. This publishes both languages and the installer together.
   Verify [home](https://ariki.tools/), [inicio](https://ariki.tools/es/),
   [docs](https://ariki.tools/docs/) and [guía](https://ariki.tools/es/docs/).
   Check the language switch in both directions, the first example on mobile, the chart
   and the downloadable installer. Compare the visible text to the merged revision.
   A successful HTTP response alone can still be an older build.
6. **First release.**
   ```bash
   git tag -a v0.3.0 -m "ariki 0.3.0" && git push origin v0.3.0
   ```
   *Check:* the `release` workflow is green; the release has 4 archives, `checksums-sha256.txt`
   and `install.sh`; `ariki-tools/homebrew-tap` has `Formula/ariki.rb`; crates.io lists ariki.
   Then, on a machine without ariki: `brew install ariki-tools/tap/ariki && ariki --version`.
7. **Tell people.** kimün's author (ariki builds on kimün and recommends lonko), the agent CLI
   communities, and a short post with the numbers from docs/WHY.md.

## Hosted runner capacity

Every PR runs the full suite on Ubuntu and macOS. Both platforms test the Node.js feed and observer with synthetic Codex events against the local build. Changes limited to docs, site, brand
or top-level Markdown use Intel macOS. Other changes start on native Apple Silicon with `macos-26`. The required check name stays stable across runner image updates.
Changes to CI scripts or workflows also run the full Intel suite and ARM64 build.
The required `test (macos-latest)` always runs on a Mac. A failed comparison
blocks the matrix. A new push cancels older CI runs for the same PR only.
Intel jobs build Kimün from its pinned 0.54.0 source revision because upstream
does not ship an Intel Mac archive.

Release jobs build both Mac archives on `macos-26-intel`. The Apple Silicon
build uses the Apple SDK and Rust ARM64 target. Intel PR jobs exercise this
same build path. Check the Mach-O architecture with `lipo` before packaging.
Only native builds execute the binary. Verify the published ARM64 installer
on Apple Silicon before announcing a release. Linux builds remain native.
Repeat runs on the same PR reuse Rust dependencies keyed by image,
architecture, Rust version and Cargo.lock. A cache hit still runs all checks.
Release builds use a clean target directory and never restore PR artifacts.

The default branch's Runner capacity workflow reads job metadata after a failed
CI or release run. It checks out only trusted maintenance code and never reads
PR artifacts. It requests up to two retries when every failed job is a test or
build that received no runner, ran no steps and has GitHub's allocation error.
It leaves test failures, mixed failures and publication errors for review.
If only the native `test (macos-latest)` job missed allocation, the maintenance workflow requests a full CI rerun. This recomputes
the matrix. The platform job reads the earlier attempts and their GitHub annotations
with read-only permissions. It selects `macos-15` only for a confirmed miss
on `macos-26`. The job verifies ARM64 before running the same suite under the
same required check name. If the alternate also misses allocation, the last automatic attempt returns
to `macos-26`. An actual test failure stops automatic retries. A manual retry keeps the image
that ran the failed test. Incomplete job lists stop selection. The extra Ubuntu
and DCO runs are the cost of refreshing the matrix.

For other eligible capacity failures only the failed jobs and their skipped
dependents restart. Release jobs never use the CI image switch. Both native
images can run out of capacity. Review the [macOS 15 retirement schedule](https://github.com/actions/runner-images/issues/15456)
before August 2027. If the alternate image is retired, remove it from the
selector and matrix together.
If capacity stays unavailable, inspect the annotations and retry only when a
runner is available. Never move a tag or repeat a successful publication.

Run `python3 -m unittest discover -s .github/scripts` to exercise the retry
decision without a GitHub token or network requests.
