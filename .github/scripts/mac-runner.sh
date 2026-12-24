#!/usr/bin/env bash
set -euo pipefail

# Compare both sides of renames. A missing merge base must stop CI.
if git diff --quiet --no-ext-diff --no-renames "$1...$2" -- . \
    ':(exclude,top,glob)*.md' ':(exclude)docs/' ':(exclude)site/' \
    ':(exclude)brand/' ':(exclude).github/'; then
  echo macos-26-intel
else
  status=$?
  if [[ $status != 1 ]]; then exit "$status"; fi
  echo macos-15
fi
