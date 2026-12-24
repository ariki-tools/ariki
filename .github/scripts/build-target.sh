#!/usr/bin/env bash
set -euo pipefail

verify_host() {
  case "$1:$2" in
    "$2:$2") return ;;
    x86_64-apple-darwin:aarch64-apple-darwin) xcrun --sdk macosx --show-sdk-path ;;
    *) echo "Unexpected build pair $1 -> $2" >&2; exit 1 ;;
  esac
}

verify_mac() {
  local expected actual
  case "$1" in
    aarch64-apple-darwin) expected=arm64 ;;
    x86_64-apple-darwin) expected=x86_64 ;;
    *) return ;;
  esac
  actual=$(xcrun lipo -archs "$2")
  if [[ "$actual" != "$expected" ]]; then
    echo "Expected $expected, got $actual" >&2
    exit 1
  fi
}

target=${1:?missing Rust target}
host=$(rustc -vV | sed -n 's/^host: //p')
verify_host "$host" "$target"
cargo build --locked --release --target "$target"
binary="target/$target/release/ariki"
verify_mac "$target" "$binary"
if [[ "$target" == "$host" ]]; then "$binary" --version; fi
