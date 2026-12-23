# Contributing

Ariki improves with evidence from daily use. The most valuable contributions, in order:

1. **Payload fixtures.** Run an agent CLI under Ariki and save the JSON its hooks receive (as a
   fixture named `<agent>-<event>.json` in the test suite, secrets removed). Adapters are only as
   good as these.
2. **Field reports.** `ariki stats --json` over a few weeks, with what you changed in
   `.ariki.toml` and why (there is an issue template for it).
3. **Guard rules** with tests of what they catch and of what they must let through.
4. **Linters for more languages**: one entry in `src/checks/lint.rs`.
5. Corrections to [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md), with sources.

Big changes (a new default gate or rule, the hook protocol, the configuration format, the data
Ariki records) start as an RFC: see [GOVERNANCE.md](GOVERNANCE.md).

## Sign your commits (DCO)

There is no CLA. Each commit certifies the [Developer Certificate of Origin](https://developercertificate.org/)
with a `Signed-off-by:` line: commit with `git commit -s`. CI and Ariki's own commit-msg gate
check it.

## Ground rules

- Few dependencies, and fast start-up: Ariki runs inside every hook, on every machine.
- Every hook fails open on Ariki's own errors and never traps an agent.
- Whatever goes back to a model is capped: tokens are the users' money.
- Nothing leaves the machine unless the user configures it.
- The project keeps kimün grade A++: the push gate fails if a change lowers the score.

## Development

Run `just test` to check the website and run Rust tests in an isolated home
directory. The website tests use Python 3.9+ (standard library only).

For optional Codex integration research, run `python3 tests/codex_probe.py`
with Git, Codex and Ariki on PATH. See [RFC 0004](docs/rfcs/0004-live-hook-verification.md)
for the limits of this inventory check and the separate live test.
Use `just site-check` for the offline [website checks](docs/LAUNCH.md#website-checks).
Installing the Ariki binary does not require Python.

For the offline [hook outcome experiment](docs/rfcs/0006-hook-outcomes.md),
run `python3 -B tests/test_hook_outcomes.py`. The tests use synthetic events.

```bash
cargo test                                     # the end-to-end tests need km installed
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo install --path . && ariki init           # run Ariki's own gates on your clones
```

Commits follow Conventional Commits (`type(scope): summary`), signed off.
