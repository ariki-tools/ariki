# ariki's own tasks: `just <task>`. ariki calls `just lint` and `just test` before a push;
# `just ci` is the whole CI, run locally.

default:
    @just --list

# build the binary
build:
    cargo build --release

# install this checkout as `ariki`
install:
    cargo install --quiet --path .

# Fixture repositories must not inherit personal signing settings or hook managers.
test: site-check
    #!/bin/sh
    set -eu
    test_home=$(mktemp -d)
    trap 'rm -rf "$test_home"' EXIT
    export CARGO_HOME="${CARGO_HOME:-$HOME/.cargo}"
    export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
    export GIT_AUTHOR_NAME=Tester GIT_COMMITTER_NAME=Tester
    export GIT_AUTHOR_EMAIL=test@example.org GIT_COMMITTER_EMAIL=test@example.org
    node tests/codex-hook-feed.mjs > /dev/null
    HOME="$test_home" cargo test --quiet
    cargo build --quiet
    for guide in site/src/content/docs/docs/reference/guard-rules.md site/src/content/docs/es/docs/reference/guard-rules.md; do
        HOME="$test_home" "${CARGO_TARGET_DIR:-target}/debug/ariki" knowledge check < "$guide"
    done
    HOME="$test_home" node tests/codex-observer.mjs "${CARGO_TARGET_DIR:-target}/debug/ariki"

lint:
    cargo fmt --check
    cargo clippy --all-targets --quiet -- -D warnings

fmt:
    cargo fmt

# code health, as the push gate sees it
health:
    km score --format short

# the local CI: health gates, secrets, lint and tests in parallel, on HEAD
ci *args:
    ariki ci {{args}}

# worktrees: `just wt new feat/x`, `just wt sync`, `just wt clean`
wt *args:
    ariki wt {{args}}

# rebuild the logo in every size (brand/) and the site's copies
brand:
    sh brand/build.sh

# validate the publication payload offline
site-check:
    sh site/deploy.sh --check

# publish the site (needs `wrangler login`)
site:
    sh site/deploy.sh
