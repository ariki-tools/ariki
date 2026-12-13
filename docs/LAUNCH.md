# Launch checklist

What is ready, and the steps that need the maintainer's accounts. In order.

## Ready in the repository
- Rust binary, 50 tests, kimün A++ (97.4), clippy with warnings as errors.
- CI (`ci.yml`): fmt, clippy and tests on Linux and macOS; DCO check on pull requests.
- Release (`release.yml`, on a `v*` tag): binaries for macOS and Linux (arm64 and x86_64),
  checksums, GitHub release with `install.sh`, Homebrew formula, crates.io.
- `install.sh` (checksum-verified), `ariki setup`, the site in `site/` with `site/deploy.sh`.
- Governance: LICENSE (MIT), GOVERNANCE, CODE_OF_CONDUCT, SECURITY, CODEOWNERS, templates.

## Steps
1. **Email.** Cloudflare → ariki.tools → Email Routing: forward `andres@`, `hola@`, `conduct@`,
   `security@` to the maintainer's inbox. Verify `andres@ariki.tools` in GitHub → Settings → Emails.
2. **Repositories.**
   ```bash
   gh repo create ariki-tools/ariki --public --source . --push \
     --description "Quality gates, guardrails and observability for coding agents" \
     --homepage https://ariki.tools
   gh repo edit ariki-tools/ariki --add-topic ai-agents,claude-code,codex,git-hooks,code-quality,rust
   gh repo create ariki-tools/homebrew-tap --public --description "Homebrew formulae for ariki"
   ```
3. **Repository settings.** Enable private vulnerability reporting (Security tab). Protect
   `main`: pull request required, checks `test` and `dco` required, no force pushes.
4. **Secrets** (ariki repository → Settings → Secrets → Actions):
   - `HOMEBREW_TAP_TOKEN`: a fine-grained token with contents write on `ariki-tools/homebrew-tap`.
   - `CARGO_REGISTRY_TOKEN`: from crates.io → Account → API tokens (publish-new, publish-update).
5. **Site.** `npx wrangler login`, create the Pages project `ariki`, run `site/deploy.sh`, and
   add the custom domain `ariki.tools` to the project (DNS is already in Cloudflare).
6. **First release.** Bump `Cargo.toml` to 0.3.0, commit, then
   `git tag -s v0.3.0 -m "ariki 0.3.0" && git push origin v0.3.0`. Check the release, then
   `brew install ariki-tools/tap/ariki` and `curl -fsSLO https://ariki.tools/install.sh && sh install.sh`
   on a clean machine.
7. **Tell people.** kimün's author (ariki builds on kimün and recommends lonko), the agent CLI
   communities, and a short post with the numbers from docs/WHY.md.
