#!/bin/sh
# Install ariki from this checkout: links bin/ariki into ~/.local/bin.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
dest="${ARIKI_BIN_DIR:-$HOME/.local/bin}"
python3 -c 'import sys; sys.exit(0 if sys.version_info >= (3, 11) else 1)' \
  || { echo "ariki needs Python 3.11+" >&2; exit 1; }
mkdir -p "$dest"
ln -sf "$here/bin/ariki" "$dest/ariki"
echo "ariki linked into $dest/ariki"
command -v km >/dev/null 2>&1 || echo "next: install kimün (brew install lnds/kimun/kimun, or cargo install kimun)"
case ":$PATH:" in *":$dest:"*) ;; *) echo "add $dest to your PATH" ;; esac
