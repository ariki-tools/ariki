## What and why

<!-- The problem, and how this solves it. Link the issue or RFC. -->

## Evidence

<!-- Tests added, `ariki stats` before/after for rule or threshold changes, km score. -->

## Checklist

- [ ] Every commit is signed off (`git commit -s`, Developer Certificate of Origin)
- [ ] `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` pass
- [ ] `km score` did not drop (the push gate checks it)
- [ ] A new guard rule has tests of what it blocks and of what it must let through
- [ ] Docs updated (README, LEEME, templates) if behavior or configuration changed
