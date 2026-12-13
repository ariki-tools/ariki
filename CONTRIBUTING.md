# Contributing

ariki improves with evidence from daily use. The most valuable contributions, in order:

1. **Payload fixtures.** Run an agent CLI under ariki and save the JSON its hooks receive
   (as a fixture named `<agent>-<event>.json` in the test suite, secrets removed). Adapters are only as good as these.
2. **Field reports.** `ariki stats --json` over a few weeks, with what you changed in
   `.ariki.toml` and why. Open an issue titled `data: <your context>`.
3. **Guard rules** with a test of what they catch and what they must let through.
4. **Linters for more languages**: one entry in `checks.LINTERS`.
5. Corrections to [docs/STATE_OF_THE_ART.md](docs/STATE_OF_THE_ART.md), with sources.

## Ground rules

- Standard library only. ariki runs inside every hook; dependencies and start-up time cost
  everyone, every time.
- Every hook must fail open on ariki's own errors and never trap an agent.
- Whatever goes back to a model is capped: tokens are the users' money.
- Nothing leaves the machine unless the user configures it.

## Development

```bash
python3 -m unittest discover -s tests -t .     # the end-to-end tests need km installed
./bin/ariki doctor
```

This repository runs its own gates: `./bin/ariki init` once after cloning. Commits follow
Conventional Commits.
