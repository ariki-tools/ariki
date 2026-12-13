#!/bin/sh
# Install ariki: download the release binary for this machine, verify its checksum,
# put it in ~/.local/bin (or $ARIKI_INSTALL_DIR), then show what else is needed.
#
#   curl -fsSLO https://ariki.tools/install.sh && less install.sh && sh install.sh
#
set -eu

repo="ariki-tools/ariki"
version="${ARIKI_VERSION:-latest}"
dest="${ARIKI_INSTALL_DIR:-$HOME/.local/bin}"

fail() { echo "ariki install: $*" >&2; exit 1; }

target() {
  case "$(uname -s)-$(uname -m)" in
    Darwin-arm64) echo aarch64-apple-darwin ;;
    Darwin-x86_64) echo x86_64-apple-darwin ;;
    Linux-x86_64) echo x86_64-unknown-linux-gnu ;;
    Linux-aarch64 | Linux-arm64) echo aarch64-unknown-linux-gnu ;;
    *) fail "no release binary for $(uname -s) $(uname -m); use: cargo install --git https://github.com/$repo" ;;
  esac
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

url_base() {
  if [ "$version" = latest ]; then echo "https://github.com/$repo/releases/latest/download"
  else echo "https://github.com/$repo/releases/download/$version"; fi
}

# download <asset> <dir>: fetch the asset and refuse it unless its checksum matches.
download() {
  echo "downloading $1 ($version)"
  curl -fsSL "$(url_base)/$1" -o "$2/$1"
  curl -fsSL "$(url_base)/checksums-sha256.txt" -o "$2/checksums.txt"
  expected=$(grep " $1\$" "$2/checksums.txt" | cut -d' ' -f1)
  [ -n "$expected" ] || fail "no checksum published for $1"
  [ "$(sha256 "$2/$1")" = "$expected" ] || fail "checksum mismatch for $1: refusing to install"
}

place() {
  tar -xzf "$1" -C "$(dirname "$1")"
  mkdir -p "$dest"
  install -m 0755 "$(dirname "$1")/ariki" "$dest/ariki"
  echo "installed $("$dest/ariki" --version) in $dest"
  case ":$PATH:" in *":$dest:"*) ;; *) echo "add $dest to your PATH" ;; esac
}

main() {
  command -v curl >/dev/null 2>&1 || fail "curl is required"
  asset="ariki-$(target).tar.gz"
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  download "$asset" "$tmp"
  place "$tmp/$asset"
  echo
  "$dest/ariki" setup || true
  echo
  echo "next: ariki setup --yes   (installs what is missing)"
  echo "      cd your-repo && ariki init"
}

main "$@"
