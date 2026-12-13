# Contributing

ariki improves with evidence from daily use. The most valuable contributions, in order:

1. **Payload fixtures.** Run an agent CLI under ariki and save the JSON its hooks receive (as a
   fixture named `<agent>-<event>.json` in the test suite, secrets removed). Adapters are only as
   good as these.
2. **Field reports.** `ariki stats --json` over a few weeks, with what you changed in
   `.ariki.toml` and why (there is an issue template for it).
3. **Guard rules** with tests of what they catch and of what they must let through.
4. **Linters for more languages**: one entry in `src/checks/lint.rs`.
5. Corrections to [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md), with sources.

Big changes (a new default gate or rule, the hook protocol, the configuration format, the data
ariki records) start as an RFC: see [GOVERNANCE.md](GOVERNANCE.md).

## Sign your commits (DCO)

There is no CLA. Each commit certifies the [Developer Certificate of Origin](https://developercertificate.org/)
with a `Signed-off-by:` line: commit with `git commit -s`. CI and ariki's own commit-msg gate
check it.

## Ground rules

- Few dependencies, and fast start-up: ariki runs inside every hook, on every machine.
- Every hook fails open on ariki's own errors and never traps an agent.
- Whatever goes back to a model is capped: tokens are the users' money.
- Nothing leaves the machine unless the user configures it.
- The project keeps kimün grade A++: the push gate fails if a change lowers the score.

## Development

```bash
cargo test                                     # the end-to-end tests need km installed
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo install --path . && ariki init           # run ariki's own gates on your clones
```

Commits follow Conventional Commits (`type(scope): summary`), signed off.
